use async_trait::async_trait;
use sagacore::state::MemoryStateStore;
use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("step error")]
struct StepError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Counter(u32);

struct RecordingStep {
    name: &'static str,
    order: Arc<Mutex<Vec<&'static str>>>,
}

#[async_trait]
impl SagaStep for RecordingStep {
    type Input = Counter;
    type Output = Counter;
    type Error = StepError;

    fn name(&self) -> &str {
        self.name
    }

    async fn execute(&self, input: Counter) -> Result<Counter, StepError> {
        self.order.lock().unwrap().push(self.name);
        Ok(Counter(input.0 + 1))
    }

    async fn compensate(&self, _output: Counter) -> Result<(), StepError> {
        Ok(())
    }
}

#[tokio::test]
async fn steps_run_in_declared_order() {
    let order = Arc::new(Mutex::new(Vec::new()));

    let saga = SagaBuilder::new("order_test")
        .step(RecordingStep {
            name: "first",
            order: order.clone(),
        })
        .step(RecordingStep {
            name: "second",
            order: order.clone(),
        })
        .step(RecordingStep {
            name: "third",
            order: order.clone(),
        })
        .build();

    let executor = SagaExecutor::new(saga, MemoryStateStore::new());
    let result: Counter = executor.run(Counter(0)).await.expect("saga should succeed");

    assert_eq!(result.0, 3);
    assert_eq!(*order.lock().unwrap(), vec!["first", "second", "third"]);
}
