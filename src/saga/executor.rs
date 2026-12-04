use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::audit::AuditLog;
use crate::compensation::CompensationStack;
use crate::error::{SagaError, SagaResult};
use crate::retry::RetryPolicy;
use crate::state::{SagaProgress, SagaStateStore, SagaStatus};

use super::Saga;

/// Runs a compiled [`Saga`]: executes steps in order, persisting progress
/// as it goes, and on failure compensates already-completed steps in
/// reverse (LIFO) order.
pub struct SagaExecutor<Store: SagaStateStore> {
    saga: Saga,
    store: Store,
    retry_policy: RetryPolicy,
    audit: AuditLog,
}

impl<Store: SagaStateStore> SagaExecutor<Store> {
    pub fn new(saga: Saga, store: Store) -> Self {
        Self {
            saga,
            store,
            retry_policy: RetryPolicy::default(),
            audit: AuditLog::new(),
        }
    }

    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    /// Run the saga to completion, starting a fresh instance.
    pub async fn run<I, O>(&self, input: I) -> SagaResult<O>
    where
        I: Serialize,
        O: DeserializeOwned,
    {
        let saga_id = Uuid::new_v4();
        let input_value =
            serde_json::to_value(input).map_err(crate::error::StateStoreError::from)?;

        self.store
            .save_progress(&SagaProgress {
                saga_id,
                saga_name: self.saga.name().to_string(),
                status: SagaStatus::Running,
                next_step_index: 0,
                completed: Vec::new(),
                last_input: input_value.clone(),
            })
            .await?;

        self.run_from(saga_id, 0, Vec::new(), input_value).await
    }

    /// Resume (or start) a saga instance with a known id, beginning at
    /// `start_index` with `completed` already-finished steps restored onto
    /// the compensation stack. Used both for a fresh run (`start_index`
    /// `0`, `completed` empty) and by [`crate::recovery`] when resuming
    /// after a crash from persisted progress.
    pub(crate) async fn run_from<O>(
        &self,
        saga_id: Uuid,
        start_index: usize,
        completed: Vec<crate::compensation::CompletedStep>,
        input: Value,
    ) -> SagaResult<O>
    where
        O: DeserializeOwned,
    {
        let mut stack = CompensationStack::new();
        for step in completed {
            stack.push(step.step_index, step.step_name, step.output);
        }
        let mut current = input;

        for (index, step) in self.saga.steps.iter().enumerate().skip(start_index) {
            self.audit.record_start(saga_id, step.name(), index);

            let result = self
                .retry_policy
                .run(|| step.execute(current.clone()))
                .await;

            match result {
                Ok(output) => {
                    self.audit.record_success(saga_id, step.name(), index);
                    stack.push(index, step.name(), output.clone());
                    current = output;

                    self.store
                        .save_progress(&SagaProgress {
                            saga_id,
                            saga_name: self.saga.name().to_string(),
                            status: SagaStatus::Running,
                            next_step_index: index + 1,
                            completed: stack.completed_steps().to_vec(),
                            last_input: current.clone(),
                        })
                        .await?;
                }
                Err(source) => {
                    self.audit
                        .record_failure(saga_id, step.name(), index, source.as_ref());

                    self.store
                        .save_progress(&SagaProgress {
                            saga_id,
                            saga_name: self.saga.name().to_string(),
                            status: SagaStatus::Compensating,
                            next_step_index: index,
                            completed: stack.completed_steps().to_vec(),
                            last_input: current.clone(),
                        })
                        .await?;

                    self.compensate(saga_id, &mut stack).await?;

                    return Err(SagaError::StepFailed {
                        step: step.name().to_string(),
                        source,
                    });
                }
            }
        }

        self.store.mark_complete(saga_id).await?;
        Ok(serde_json::from_value(current).map_err(crate::error::StateStoreError::from)?)
    }

    /// Walk the compensation stack in reverse, running each completed
    /// step's compensating action. If a compensation itself fails, the
    /// saga is left in a state that needs operator attention.
    pub(crate) async fn compensate(
        &self,
        saga_id: Uuid,
        stack: &mut CompensationStack,
    ) -> SagaResult<()> {
        while let Some(completed) = stack.pop() {
            let step = &self.saga.steps[completed.step_index];

            self.audit.record_compensation_start(
                saga_id,
                &completed.step_name,
                completed.step_index,
            );

            if let Err(source) = step.compensate(completed.output).await {
                self.audit.record_compensation_failure(
                    saga_id,
                    &completed.step_name,
                    completed.step_index,
                    source.as_ref(),
                );

                self.store.mark_needs_intervention(saga_id).await?;

                return Err(SagaError::CompensationFailed {
                    step: completed.step_name,
                    saga_id,
                    source,
                });
            }

            self.audit.record_compensation_success(
                saga_id,
                &completed.step_name,
                completed.step_index,
            );
        }

        self.store.mark_compensated(saga_id).await?;
        Ok(())
    }
}
