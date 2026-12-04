use thiserror::Error;

/// Errors that can occur while building, executing, or recovering a saga.
#[derive(Debug, Error)]
pub enum SagaError {
    #[error("step '{step}' failed: {source}")]
    StepFailed {
        step: String,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    /// The worst case: a compensating action itself failed. The saga is now
    /// in an inconsistent state that needs operator attention.
    #[error("compensation for step '{step}' failed: {source}; saga instance {saga_id} requires manual intervention")]
    CompensationFailed {
        step: String,
        saga_id: uuid::Uuid,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[error("state store error: {0}")]
    StateStore(#[from] StateStoreError),

    #[error("saga instance {0} not found")]
    InstanceNotFound(uuid::Uuid),
}

#[derive(Debug, Error)]
pub enum StateStoreError {
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[cfg(feature = "postgres")]
    #[error("postgres error: {0}")]
    Postgres(#[from] sqlx::Error),

    #[error("backend error: {0}")]
    Backend(String),
}

pub type SagaResult<T> = Result<T, SagaError>;
