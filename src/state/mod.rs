mod memory;
#[cfg(feature = "postgres")]
mod postgres;

pub use memory::MemoryStateStore;
#[cfg(feature = "postgres")]
pub use postgres::PostgresStateStore;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::compensation::CompletedStep;
use crate::error::StateStoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SagaStatus {
    Running,
    Completed,
    Compensating,
    Compensated,
    NeedsIntervention,
}

/// A snapshot of a saga instance's progress, durable enough to resume
/// execution after a crash.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SagaProgress {
    pub saga_id: Uuid,
    pub saga_name: String,
    pub status: SagaStatus,
    pub next_step_index: usize,
    pub completed: Vec<CompletedStep>,
    pub last_input: Value,
}

impl Serialize for CompletedStep {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("CompletedStep", 3)?;
        s.serialize_field("step_index", &self.step_index)?;
        s.serialize_field("step_name", &self.step_name)?;
        s.serialize_field("output", &self.output)?;
        s.end()
    }
}

impl<'de> Deserialize<'de> for CompletedStep {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Raw {
            step_index: usize,
            step_name: String,
            output: Value,
        }
        let raw = Raw::deserialize(deserializer)?;
        Ok(CompletedStep {
            step_index: raw.step_index,
            step_name: raw.step_name,
            output: raw.output,
        })
    }
}

/// Where a saga's progress is persisted, so an orchestrator process that
/// crashes mid-saga can resume rather than leaving a transaction half-done.
#[async_trait]
pub trait SagaStateStore: Send + Sync {
    async fn save_progress(&self, progress: &SagaProgress) -> Result<(), StateStoreError>;

    async fn load_progress(&self, saga_id: Uuid) -> Result<Option<SagaProgress>, StateStoreError>;

    /// All instances left in `Running` or `Compensating` status, for
    /// recovery on orchestrator startup.
    async fn load_incomplete(&self) -> Result<Vec<SagaProgress>, StateStoreError>;

    async fn mark_complete(&self, saga_id: Uuid) -> Result<(), StateStoreError>;

    async fn mark_compensated(&self, saga_id: Uuid) -> Result<(), StateStoreError>;

    async fn mark_needs_intervention(&self, saga_id: Uuid) -> Result<(), StateStoreError>;
}
