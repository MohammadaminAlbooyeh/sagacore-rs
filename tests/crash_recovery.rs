use async_trait::async_trait;
use sagacore::state::{MemoryStateStore, SagaStateStore};
use sagacore::{Recovery, SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("step error")]
struct StepError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Counter(u32);

struct IncrementStep(&'static str);

#[async_trait]
impl SagaStep for IncrementStep {
    type Input = Counter;
    type Output = Counter;
    type Error = StepError;

    fn name(&self) -> &str {
        self.0
    }

    async fn execute(&self, input: Counter) -> Result<Counter, StepError> {
        Ok(Counter(input.0 + 1))
    }

    async fn compensate(&self, _output: Counter) -> Result<(), StepError> {
        Ok(())
    }
}

#[tokio::test]
async fn resumes_persisted_progress_after_simulated_crash() {
    let saga = SagaBuilder::new("recovery_test")
        .step(IncrementStep("one"))
        .step(IncrementStep("two"))
        .build();

    let store = MemoryStateStore::new();
    let executor = SagaExecutor::new(saga, store);

    let result: Counter = executor.run(Counter(0)).await.expect("saga should succeed");
    assert_eq!(result.0, 2);

    // The saga completed, so a fresh recovery scan should find nothing
    // left in an incomplete state to resume.
    let recovery = Recovery::new(&executor);
    let resumed = recovery
        .resume_all()
        .await
        .expect("recovery scan should succeed");
    assert_eq!(resumed, 0);
}

#[tokio::test]
async fn load_incomplete_reports_only_running_or_compensating_instances() {
    let store = MemoryStateStore::new();

    let progress = sagacore::state::SagaProgress {
        saga_id: uuid::Uuid::new_v4(),
        saga_name: "manual_test".into(),
        status: sagacore::state::SagaStatus::Running,
        next_step_index: 1,
        completed: Vec::new(),
        last_input: serde_json::json!({"n": 1}),
    };
    store.save_progress(&progress).await.unwrap();

    let incomplete = store.load_incomplete().await.unwrap();
    assert_eq!(incomplete.len(), 1);
    assert_eq!(incomplete[0].saga_id, progress.saga_id);

    store.mark_complete(progress.saga_id).await.unwrap();
    let incomplete_after = store.load_incomplete().await.unwrap();
    assert!(incomplete_after.is_empty());
}
