use async_trait::async_trait;

/// A single step in a saga: a forward action paired with a compensating
/// (rollback) action.
///
/// `Input` and `Output` are checked at compile time rather than being
/// stringly-typed, so composing steps that don't fit together is a type
/// error, not a runtime surprise.
#[async_trait]
pub trait SagaStep: Send + Sync {
    type Input: Send + Sync + Clone;
    type Output: Send + Sync + Clone;
    type Error: std::error::Error + Send + Sync + 'static;

    /// A stable, human-readable name used in the audit log and in error
    /// messages. Should not change between deployments of the same step.
    fn name(&self) -> &str;

    /// Run the forward action.
    async fn execute(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;

    /// Undo the forward action. Receives the output the forward action
    /// produced, since compensation often needs it (e.g. a reservation ID
    /// to release).
    async fn compensate(&self, output: Self::Output) -> Result<(), Self::Error>;
}
