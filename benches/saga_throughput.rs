use async_trait::async_trait;
use criterion::{criterion_group, criterion_main, Criterion};
use sagacore::state::MemoryStateStore;
use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::runtime::Runtime;

#[derive(Debug, Error)]
#[error("step error")]
struct StepError;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Counter(u32);

struct IncrementStep;

#[async_trait]
impl SagaStep for IncrementStep {
    type Input = Counter;
    type Output = Counter;
    type Error = StepError;

    fn name(&self) -> &str {
        "increment"
    }

    async fn execute(&self, input: Counter) -> Result<Counter, StepError> {
        Ok(Counter(input.0 + 1))
    }

    async fn compensate(&self, _output: Counter) -> Result<(), StepError> {
        Ok(())
    }
}

fn bench_saga_throughput(c: &mut Criterion) {
    let rt = Runtime::new().expect("failed to build tokio runtime");

    c.bench_function("five_step_saga_run", |b| {
        b.iter(|| {
            rt.block_on(async {
                let saga = SagaBuilder::new("bench_saga")
                    .step(IncrementStep)
                    .step(IncrementStep)
                    .step(IncrementStep)
                    .step(IncrementStep)
                    .step(IncrementStep)
                    .build();

                let executor = SagaExecutor::new(saga, MemoryStateStore::new());
                let _: Counter = executor.run(Counter(0)).await.expect("saga should succeed");
            })
        })
    });
}

criterion_group!(benches, bench_saga_throughput);
criterion_main!(benches);
