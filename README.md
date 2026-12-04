# sagacore

[![crates.io](https://img.shields.io/crates/v/sagacore.svg)](https://crates.io/crates/sagacore)
[![docs.rs](https://docs.rs/sagacore/badge.svg)](https://docs.rs/sagacore)
[![license](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](#license)

A Saga pattern orchestration library for distributed transactions across microservices, written in Rust.

## Why

When a business transaction spans several independent microservices — each with its own database — a traditional two-phase-commit transaction usually isn't available or desirable. The Saga pattern solves this by breaking the transaction into a sequence of local steps, each paired with a compensating (rollback) action. If any step fails partway through, `sagacore` walks the already-completed steps in reverse and runs their compensations, so the system ends up consistent even though no single ACID transaction ever spanned all of it.

This is especially relevant for fintech systems (payments, inventory, order processing) where you need both correctness and a clear audit trail of what happened and when.

```mermaid
flowchart LR
    Start([Start saga]) --> S1[Reserve Inventory]
    S1 -- ok --> S2[Charge Payment]
    S2 -- ok --> S3[Ship Order]
    S3 -- ok --> Done([Saga complete])

    S2 -- fails --> C1[Compensate: Release Inventory]
    S3 -- fails --> C2[Compensate: Refund Payment]
    C2 --> C1
    C1 --> Failed([Saga rolled back])
```

## Features

- **Type-checked steps** — each `SagaStep` is generic over its input/output types, checked at compile time.
- **Automatic compensation** — on failure, already-completed steps are compensated in LIFO order.
- **Crash recovery** — saga progress is persisted, so a crashed orchestrator can resume on restart.
- **Audit log** — every step execution, timing, and outcome is recorded for later reconstruction.
- **Retry policy** — per-step retries with backoff for transient failures.
- **Pluggable state store** — in-memory for tests, Postgres for production (`postgres` feature).

## Installation

```sh
cargo add sagacore
```

To enable the Postgres-backed state store or HTTP step helpers:

```sh
cargo add sagacore --features postgres
cargo add sagacore --features http
cargo add sagacore --features full
```

## Quick start

```rust
use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
use sagacore::state::MemoryStateStore;

// define steps implementing SagaStep (each with an Input, Output and Error type,
// an execute(), and a compensate() for rollback), then:
let saga = SagaBuilder::new("order_payment_saga")
    .step(ReserveInventory)
    .step(ChargePayment)
    .step(ShipOrder)
    .build();

let executor = SagaExecutor::new(saga, MemoryStateStore::new());
let shipment = executor.run::<_, Shipment>(order_input).await?;
```

See `examples/order_payment_saga.rs` for a complete walkthrough, `examples/crash_recovery_demo.rs` for a demonstration of resuming a saga after a simulated crash, and `examples/multi_service_http_saga.rs` for steps that call out to HTTP services (`http` feature).

## Feature flags

| Feature    | Description                                   |
|------------|------------------------------------------------|
| `memory`   | In-process state store (default)               |
| `postgres` | Durable Postgres-backed state store             |
| `http`     | HTTP step helpers via `reqwest`                 |
| `full`     | Enables `postgres` and `http`                   |

## Testing

```sh
# unit + integration tests (excludes the Postgres container test)
cargo test --features http

# full test suite, requires Docker for the Postgres testcontainer
cargo test --all-features
```

## Contributing

Issues and pull requests are welcome at [github.com/MohammadaminAlbooyeh/sagacore-rs](https://github.com/MohammadaminAlbooyeh/sagacore-rs). Please run `cargo fmt` and `cargo clippy --all-targets --all-features` before submitting.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
