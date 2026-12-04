use crate::error::SagaResult;
use crate::saga::SagaExecutor;
use crate::state::{SagaProgress, SagaStateStore, SagaStatus};

/// On orchestrator startup, scans the state store for any saga left in an
/// incomplete state (crash mid-execution) and resumes it: either
/// continuing forward from where it left off, or finishing the
/// compensation that was already in progress.
pub struct Recovery<'a, Store: SagaStateStore> {
    executor: &'a SagaExecutor<Store>,
}

impl<'a, Store: SagaStateStore> Recovery<'a, Store> {
    pub fn new(executor: &'a SagaExecutor<Store>) -> Self {
        Self { executor }
    }

    /// Resume every saga instance the store reports as `Running` or
    /// `Compensating`. Returns the number of instances resumed.
    pub async fn resume_all(&self) -> SagaResult<usize> {
        let incomplete = self.executor.store().load_incomplete().await?;
        let count = incomplete.len();

        for progress in incomplete {
            self.resume_one(progress).await?;
        }

        Ok(count)
    }

    async fn resume_one(&self, progress: SagaProgress) -> SagaResult<()> {
        match progress.status {
            SagaStatus::Compensating => {
                let mut stack = crate::compensation::CompensationStack::new();
                for completed in progress.completed {
                    stack.push(completed.step_index, completed.step_name, completed.output);
                }
                self.executor.compensate(progress.saga_id, &mut stack).await
            }
            SagaStatus::Running => self
                .executor
                .run_from::<serde_json::Value>(
                    progress.saga_id,
                    progress.next_step_index,
                    progress.completed,
                    progress.last_input,
                )
                .await
                .map(|_| ()),
            SagaStatus::Completed | SagaStatus::Compensated | SagaStatus::NeedsIntervention => {
                Ok(())
            }
        }
    }
}
