use chrono::{DateTime, Utc};
use uuid::Uuid;

/// The kind of event recorded for a single saga step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditEventKind {
    StepStarted,
    StepSucceeded,
    StepFailed { reason: String },
    CompensationStarted,
    CompensationSucceeded,
    CompensationFailed { reason: String },
}

/// One entry in the append-only audit trail. Critical for reconstructing
/// exactly what happened, in what order, when a payment (or any other)
/// flow goes wrong.
#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub saga_id: Uuid,
    pub step_name: String,
    pub step_index: usize,
    pub kind: AuditEventKind,
    pub at: DateTime<Utc>,
}

/// Records every step's execution, timing, and outcome. The default
/// implementation emits structured `tracing` events; swap it for a
/// different sink (e.g. writing to the same durable store as saga
/// progress) by composing a type around the same recording methods.
#[derive(Default)]
pub struct AuditLog;

impl AuditLog {
    pub fn new() -> Self {
        Self
    }

    pub fn record_start(&self, saga_id: Uuid, step_name: &str, step_index: usize) {
        tracing::info!(%saga_id, step_name, step_index, "saga step started");
    }

    pub fn record_success(&self, saga_id: Uuid, step_name: &str, step_index: usize) {
        tracing::info!(%saga_id, step_name, step_index, "saga step succeeded");
    }

    pub fn record_failure(
        &self,
        saga_id: Uuid,
        step_name: &str,
        step_index: usize,
        error: &(dyn std::error::Error + Send + Sync),
    ) {
        tracing::error!(%saga_id, step_name, step_index, error = %error, "saga step failed");
    }

    pub fn record_compensation_start(&self, saga_id: Uuid, step_name: &str, step_index: usize) {
        tracing::warn!(%saga_id, step_name, step_index, "compensating saga step");
    }

    pub fn record_compensation_success(&self, saga_id: Uuid, step_name: &str, step_index: usize) {
        tracing::warn!(%saga_id, step_name, step_index, "saga step compensated");
    }

    pub fn record_compensation_failure(
        &self,
        saga_id: Uuid,
        step_name: &str,
        step_index: usize,
        error: &(dyn std::error::Error + Send + Sync),
    ) {
        tracing::error!(
            %saga_id,
            step_name,
            step_index,
            error = %error,
            "saga step compensation failed; manual intervention required"
        );
    }
}
