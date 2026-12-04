use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::StateStoreError;

use super::{SagaProgress, SagaStateStore, SagaStatus};

/// A durable, Postgres-backed state store. Required for the "resume after
/// crash" guarantee in a production deployment with more than one
/// orchestrator process.
pub struct PostgresStateStore {
    pool: PgPool,
}

impl PostgresStateStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn status_str(status: SagaStatus) -> &'static str {
        match status {
            SagaStatus::Running => "running",
            SagaStatus::Completed => "completed",
            SagaStatus::Compensating => "compensating",
            SagaStatus::Compensated => "compensated",
            SagaStatus::NeedsIntervention => "needs_intervention",
        }
    }

    fn status_from_str(s: &str) -> SagaStatus {
        match s {
            "completed" => SagaStatus::Completed,
            "compensating" => SagaStatus::Compensating,
            "compensated" => SagaStatus::Compensated,
            "needs_intervention" => SagaStatus::NeedsIntervention,
            _ => SagaStatus::Running,
        }
    }
}

#[async_trait]
impl SagaStateStore for PostgresStateStore {
    async fn save_progress(&self, progress: &SagaProgress) -> Result<(), StateStoreError> {
        let completed = serde_json::to_value(&progress.completed)?;

        sqlx::query(
            r#"
            INSERT INTO saga_instances (saga_id, saga_name, status, next_step_index, completed_steps, last_input)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (saga_id) DO UPDATE SET
                status = EXCLUDED.status,
                next_step_index = EXCLUDED.next_step_index,
                completed_steps = EXCLUDED.completed_steps,
                last_input = EXCLUDED.last_input,
                updated_at = now()
            "#,
        )
        .bind(progress.saga_id)
        .bind(&progress.saga_name)
        .bind(Self::status_str(progress.status))
        .bind(progress.next_step_index as i32)
        .bind(completed)
        .bind(&progress.last_input)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn load_progress(&self, saga_id: Uuid) -> Result<Option<SagaProgress>, StateStoreError> {
        let row = sqlx::query_as::<_, PgSagaRow>(
            "SELECT saga_id, saga_name, status, next_step_index, completed_steps, last_input FROM saga_instances WHERE saga_id = $1",
        )
        .bind(saga_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(TryInto::try_into).transpose()
    }

    async fn load_incomplete(&self) -> Result<Vec<SagaProgress>, StateStoreError> {
        let rows = sqlx::query_as::<_, PgSagaRow>(
            "SELECT saga_id, saga_name, status, next_step_index, completed_steps, last_input FROM saga_instances WHERE status IN ('running', 'compensating')",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TryInto::try_into).collect()
    }

    async fn mark_complete(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::Completed).await
    }

    async fn mark_compensated(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::Compensated).await
    }

    async fn mark_needs_intervention(&self, saga_id: Uuid) -> Result<(), StateStoreError> {
        self.set_status(saga_id, SagaStatus::NeedsIntervention)
            .await
    }
}

impl PostgresStateStore {
    async fn set_status(&self, saga_id: Uuid, status: SagaStatus) -> Result<(), StateStoreError> {
        sqlx::query("UPDATE saga_instances SET status = $1, updated_at = now() WHERE saga_id = $2")
            .bind(Self::status_str(status))
            .bind(saga_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct PgSagaRow {
    saga_id: Uuid,
    saga_name: String,
    status: String,
    next_step_index: i32,
    completed_steps: serde_json::Value,
    last_input: serde_json::Value,
}

impl TryFrom<PgSagaRow> for SagaProgress {
    type Error = StateStoreError;

    fn try_from(row: PgSagaRow) -> Result<Self, Self::Error> {
        Ok(SagaProgress {
            saga_id: row.saga_id,
            saga_name: row.saga_name,
            status: PostgresStateStore::status_from_str(&row.status),
            next_step_index: row.next_step_index as usize,
            completed: serde_json::from_value(row.completed_steps)?,
            last_input: row.last_input,
        })
    }
}
