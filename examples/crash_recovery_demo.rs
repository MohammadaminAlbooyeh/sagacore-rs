//! Demonstrates a saga resuming correctly after the orchestrator process
//! is interrupted mid-execution.
//!
//! This uses an in-memory store only for illustration: `MemoryStateStore`
//! does not actually survive a process restart. In a real deployment,
//! swap in `PostgresStateStore` (the `postgres` feature) so progress
//! genuinely outlives the process, then run `Recovery::resume_all` on
//! startup, exactly as done here.
//!
//! Run with: cargo run --example crash_recovery_demo

use async_trait::async_trait;
use sagacore::state::MemoryStateStore;
use sagacore::{Recovery, SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use thiserror::Error;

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

/// Simulates a step that crashes the process the first time it runs, then
/// succeeds on the retry after recovery resumes the saga.
struct ProcessTicket {
    crashed_once: AtomicBool,
}

#[async_trait]
impl SagaStep for ProcessTicket {
    type Input = Validated;
    type Output = Processed;
    type Error = DemoError;

    fn name(&self) -> &str {
        "process_ticket"
    }

    async fn execute(&self, validated: Validated) -> Result<Processed, DemoError> {
        if !self.crashed_once.swap(true, Ordering::SeqCst) {
            // In a real crash, the process would simply exit here before
            // persisting anything further. We simulate that by returning
            // early without panicking the demo process.
            println!("(simulated crash before processing ticket {})", validated.ticket.id);
            return Err(DemoError("simulated crash".into()));
        }
        println!("processed ticket {}", validated.ticket.id);
        Ok(Processed { validated })
    }

    async fn compensate(&self, processed: Processed) -> Result<(), DemoError> {
        println!("reverted processing for ticket {}", processed.validated.ticket.id);
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let saga = SagaBuilder::new("ticket_processing_saga")
        .step(ValidateTicket)
        .step(ProcessTicket {
            crashed_once: AtomicBool::new(false),
        })
        .build();

    let store = MemoryStateStore::new();
    let executor = SagaExecutor::new(saga, store);

    let ticket = Ticket { id: "ticket-42".into() };

    println!("--- first attempt (will fail) ---");
    let _: Result<Processed, _> = executor.run(ticket).await;

    println!("--- recovering incomplete sagas ---");
    let recovery = Recovery::new(&executor);
    match recovery.resume_all().await {
        Ok(count) => println!("resumed {count} incomplete saga(s)"),
        Err(err) => eprintln!("recovery failed: {err}"),
    }
}
