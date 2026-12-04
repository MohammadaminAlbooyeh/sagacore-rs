use async_trait::async_trait;
use sagacore::state::MemoryStateStore;
use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("intentional failure")]
struct StepError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Counter(u32);

struct OkStep {
    name: &'static str,
    compensations: Arc<Mutex<Vec<&'static str>>>,
}

#[async_trait]
impl SagaStep for OkStep {
    type Input = Counter;
    type Output = Counter;
    type Error = StepError;

    fn name(&self) -> &str {
        self.name
    }

    async fn execute(&self, input: Counter) -> Result<Counter, StepError> {
        Ok(Counter(input.0 + 1))
    }

    async fn compensate(&self, _output: Counter) -> Result<(), StepError> {
        self.compensations.lock().unwrap().push(self.name);
        Ok(())
    }
}

struct FailingStep;

#[async_trait]
impl SagaStep for FailingStep {
    type Input = Counter;
    type Output = Counter;
    type Error = StepError;

    fn name(&self) -> &str {
        "failing_step"
    }

    async fn execute(&self, _input: Counter) -> Result<Counter, StepError> {
        Err(StepError)
    }

    async fn compensate(&self, _output: Counter) -> Result<(), StepError> {
        Ok(())
    }
}

#[tokio::test]
async fn compensates_completed_steps_in_reverse_order_on_failure() {
    let compensations = Arc::new(Mutex::new(Vec::new()));

    let saga = SagaBuilder::new("compensation_test")
        .step(OkStep {
            name: "step_one",
            compensations: compensations.clone(),
        })
        .step(OkStep {
            name: "step_two",
            compensations: compensations.clone(),
        })
        .step(FailingStep)
        .build();

    let executor = SagaExecutor::new(saga, MemoryStateStore::new());
    let result: Result<Counter, _> = executor.run(Counter(0)).await;

    assert!(result.is_err(), "saga should fail at the failing step");
    assert_eq!(*compensations.lock().unwrap(), vec!["step_two", "step_one"]);
}
