//! `sagacore` implements the Saga pattern for coordinating multi-step
//! business transactions across independent microservices, running
//! compensating (rollback) actions in reverse order if any step fails.
//!
//! See the crate [README](https://github.com/MohammadaminAlbooyeh/sagacore-rs)
//! for an overview, and `examples/` for complete walkthroughs.

pub mod audit;
pub mod compensation;
pub mod error;
pub mod recovery;
pub mod retry;
pub mod saga;
pub mod state;

pub use error::{SagaError, SagaResult};
pub use recovery::Recovery;
pub use retry::RetryPolicy;
pub use saga::{Saga, SagaBuilder, SagaExecutor, SagaStep};
