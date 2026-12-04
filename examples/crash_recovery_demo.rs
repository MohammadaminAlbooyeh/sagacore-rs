//! Demonstrates a saga resuming correctly after the orchestrator process
//! is interrupted mid-execution: the next step picks up from the last
//! persisted checkpoint rather than restarting from scratch.
//!
//! This uses an in-memory store only for illustration: `MemoryStateStore`
//! does not actually survive a process restart. In a real deployment,
//! swap in `PostgresStateStore` (the `postgres` feature) so progress
//! genuinely outlives the process, then run `Recovery::resume_all` on
//! startup, exactly as done here.
//!
//! Run with: cargo run --example crash_recovery_demo

use async_trait::async_trait;
use sagacore::compensation::CompletedStep;
use sagacore::state::{MemoryStateStore, SagaProgress, SagaStateStore, SagaStatus};
use sagacore::{Recovery, SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
#[error("{0}")]
struct DemoError(String);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Ticket {
    id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Validated {
    ticket: Ticket,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Processed {
    validated: Validated,
}

struct ValidateTicket;

#[async_trait]
impl SagaStep for ValidateTicket {
    type Input = Ticket;
    type Output = Validated;
    type Error = DemoError;

    fn name(&self) -> &str {
        "validate_ticket"
    }

    async fn execute(&self, ticket: Ticket) -> Result<Validated, DemoError> {
        println!("validated ticket {}", ticket.id);
        Ok(Validated { ticket })
    }

    async fn compensate(&self, validated: Validated) -> Result<(), DemoError> {
        println!("unvalidated ticket {}", validated.ticket.id);
        Ok(())
    }
}

struct ProcessTicket;

#[async_trait]
impl SagaStep for ProcessTicket {
    type Input = Validated;
    type Output = Processed;
    type Error = DemoError;

    fn name(&self) -> &str {
        "process_ticket"
    }

    async fn execute(&self, validated: Validated) -> Result<Processed, DemoError> {
        println!("processed ticket {}", validated.ticket.id);
        Ok(Processed { validated })
    }

    async fn compensate(&self, processed: Processed) -> Result<(), DemoError> {
        println!(
            "reverted processing for ticket {}",
            processed.validated.ticket.id
        );
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let saga = SagaBuilder::new("ticket_processing_saga")
        .step(ValidateTicket)
        .step(ProcessTicket)
        .build();

    let store = MemoryStateStore::new();

    // Simulate a process that completed `validate_ticket`, persisted that
    // checkpoint, and then crashed (process killed, host rebooted, ...)
    // before `process_ticket` ever ran. This is exactly the row a durable
    // store (e.g. `PostgresStateStore`) would still hold after a restart.
    let saga_id = Uuid::new_v4();
    let ticket = Ticket {
        id: "ticket-42".into(),
    };
    let validated = Validated {
        ticket: ticket.clone(),
    };
    let validated_json = serde_json::to_value(&validated).unwrap();

    println!("--- orchestrator instance A: runs step 1, then crashes ---");
    println!("validated ticket {}", ticket.id);
    store
        .save_progress(&SagaProgress {
            saga_id,
            saga_name: "ticket_processing_saga".into(),
            status: SagaStatus::Running,
            next_step_index: 1,
            completed: vec![CompletedStep {
                step_index: 0,
                step_name: "validate_ticket".into(),
                output: validated_json.clone(),
            }],
            last_input: validated_json,
        })
        .await
        .expect("failed to persist checkpoint");
    println!("(simulated crash: process exits here, before process_ticket runs)");

    // A fresh orchestrator process starts up, builds the same saga and
    // executor against the durable store, and resumes anything left
    // incomplete -- continuing forward from step 1 rather than redoing
    // step 0.
    println!("\n--- orchestrator instance B: starts up and recovers ---");
    let executor = SagaExecutor::new(saga, store);
    let recovery = Recovery::new(&executor);

    match recovery.resume_all().await {
        Ok(count) => println!("resumed {count} incomplete saga(s)"),
        Err(err) => eprintln!("recovery failed: {err}"),
    }
}
