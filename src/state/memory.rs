use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use crate::error::StateStoreError;

use super::{SagaProgress, SagaStateStore, SagaStatus};

/// An in-process, non-durable state store. Useful for tests and
/// single-instance deployments where crash recovery across process
/// restarts isn't required.
#[derive(Default)]
pub struct MemoryStateStore {
    instances: Mutex<HashMap<Uuid, SagaProgress>>,
}

impl MemoryStateStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl SagaStateStore for MemoryStateStore {
    async fn save_progress(&self, progress: &SagaProgress) -> Result<(), StateStoreError> {
        self.instances
            .lock()
            .map_err(|_| StateStoreError::Backend("poisoned lock".into()))?
            .insert(progress.saga_id, progress.clone());
        Ok(())
    }

    async fn load_progress(&self, saga_id: Uuid) -> Result<Option<SagaProgress>, StateStoreError> {
        Ok(self
            .instances
            .lock()
            .map_err(|_| StateStoreError::Backend("poisoned lock".into()))?
            .get(&saga_id)
            .cloned())
    }

    async fn load_incomplete(&self) -> Result<Vec<SagaProgress>, StateStoreError> {
        Ok(self
            .instances
            .lock()
            .map_err(|_| StateStoreError::Backend("poisoned lock".into()))?
            .values()
            .filter(|p| matches!(p.status, SagaStatus::Running | SagaStatus::Compensating))
            .cloned()
            .collect())
    }

    async fn mark_complete(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::Completed)
    }

    async fn mark_compensated(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::Compensated)
    }

    async fn mark_needs_intervention(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::NeedsIntervention)
    }
}

impl MemoryStateStore {
    fn set_status(&self, saga_id: Uuid, status: SagaStatus) -> Result<(), StateStoreError> {
        let mut guard = self
            .instances
            .lock()
            .map_err(|_| StateStoreError::Backend("poisoned lock".into()))?;
        if let Some(progress) = guard.get_mut(&saga_id) {
            progress.status = status;
        }
        Ok(())
    }
}
