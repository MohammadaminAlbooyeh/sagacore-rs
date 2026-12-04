mod builder;
mod executor;
mod step;

pub use builder::SagaBuilder;
pub use executor::SagaExecutor;
pub use step::SagaStep;

use async_trait::async_trait;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

/// Type-erased form of [`SagaStep`], so a [`Saga`] can hold a heterogeneous
/// sequence of steps while still serializing each step's output for
/// persistence between the typed boundaries.
#[async_trait]
pub(crate) trait ErasedStep: Send + Sync {
    fn name(&self) -> &str;
    async fn execute(
        &self,
        input: Value,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>>;
    async fn compensate(
        &self,
        output: Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

pub(crate) struct ErasedStepAdapter<S>(pub S);

#[async_trait]
impl<S> ErasedStep for ErasedStepAdapter<S>
where
    S: SagaStep,
    S::Input: DeserializeOwned,
    S::Output: Serialize + DeserializeOwned,
{
    fn name(&self) -> &str {
        self.0.name()
    }

    async fn execute(
        &self,
        input: Value,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let typed_input: S::Input = serde_json::from_value(input)?;
        let output = self
            .0
            .execute(typed_input)
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
        Ok(serde_json::to_value(output)?)
    }

    async fn compensate(
        &self,
        output: Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let typed_output: S::Output = serde_json::from_value(output)?;
        self.0
            .compensate(typed_output)
            .await
            .map_err(|e| Box::new(e) as _)
    }
}

/// A compiled, ordered sequence of steps ready to run. Build one with
/// [`SagaBuilder`].
pub struct Saga {
    pub(crate) name: String,
    pub(crate) steps: Vec<Box<dyn ErasedStep>>,
}

impl Saga {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn step_count(&self) -> usize {
        self.steps.len()
    }
}
