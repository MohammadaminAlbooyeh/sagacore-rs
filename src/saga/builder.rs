use serde::{de::DeserializeOwned, Serialize};

use super::{ErasedStep, ErasedStepAdapter, Saga, SagaStep};

/// Builds a [`Saga`] by composing steps in the order they should run.
pub struct SagaBuilder {
    name: String,
    steps: Vec<Box<dyn ErasedStep>>,
}

impl SagaBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            steps: Vec::new(),
        }
    }

    /// Add the next step in the saga. Steps run in the order they're added.
    pub fn step<S>(mut self, step: S) -> Self
    where
        S: SagaStep + 'static,
        S::Input: DeserializeOwned,
        S::Output: Serialize + DeserializeOwned,
    {
        self.steps.push(Box::new(ErasedStepAdapter(step)));
        self
    }

    pub fn build(self) -> Saga {
        Saga {
            name: self.name,
            steps: self.steps,
        }
    }
}
