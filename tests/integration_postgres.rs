//! Integration tests against a real Postgres instance via `testcontainers`,
//! not a mock, so the actual SQL and schema are exercised.
//!
//! Requires the `postgres` feature: cargo test --test integration_postgres --features postgres

#![cfg(feature = "postgres")]

use sagacore::state::{PostgresStateStore, SagaProgress, SagaStateStore, SagaStatus};
use sqlx::PgPool;
use testcontainers::core::{logs::LogSource, wait::LogWaitStrategy, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{GenericImage, ImageExt};

async fn start_postgres() -> (testcontainers::ContainerAsync<GenericImage>, PgPool) {
    // The postgres entrypoint logs "database system is ready to accept
    // connections" once for the throwaway `initdb` bootstrap process and
    // again for the real server that actually accepts connections;
    // waiting for only the first occurrence races a client against a
    // server that isn't listening yet.
    let ready_twice = LogWaitStrategy::new(
        LogSource::StdErr,
        "database system is ready to accept connections",
    )
    .with_times(2);

    let image = GenericImage::new("postgres", "16-alpine")
        .with_wait_for(WaitFor::log(ready_twice))
        .with_env_var("POSTGRES_PASSWORD", "postgres")
        .with_env_var("POSTGRES_DB", "sagacore_test");

    let container = image
        .start()
        .await
        .expect("failed to start postgres container");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("failed to get mapped port");

    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/sagacore_test");
    let pool = PgPool::connect(&url)
        .await
        .expect("failed to connect to postgres");

    sqlx::query(include_str!(
        "../migrations/postgres/0001_create_saga_instances.sql"
    ))
    .execute(&pool)
    .await
    .expect("failed to run migration 0001");
    sqlx::query(include_str!(
        "../migrations/postgres/0002_create_saga_steps.sql"
    ))
    .execute(&pool)
    .await
    .expect("failed to run migration 0002");

    (container, pool)
}

#[tokio::test]
async fn saves_and_loads_progress_round_trip() {
    let (_container, pool) = start_postgres().await;
    let store = PostgresStateStore::new(pool);

    let progress = SagaProgress {
        saga_id: uuid::Uuid::new_v4(),
        saga_name: "integration_test".into(),
        status: SagaStatus::Running,
        next_step_index: 2,
        completed: Vec::new(),
        last_input: serde_json::json!({"order_id": "order-1"}),
    };

    store
        .save_progress(&progress)
        .await
        .expect("save_progress failed");

    let loaded = store
        .load_progress(progress.saga_id)
        .await
        .expect("load_progress failed")
        .expect("expected progress to be present");

    assert_eq!(loaded.saga_id, progress.saga_id);
    assert_eq!(loaded.saga_name, progress.saga_name);
    assert_eq!(loaded.next_step_index, progress.next_step_index);
    assert_eq!(loaded.last_input, progress.last_input);
}

#[tokio::test]
async fn load_incomplete_excludes_completed_instances() {
    let (_container, pool) = start_postgres().await;
    let store = PostgresStateStore::new(pool);

    let running = SagaProgress {
        saga_id: uuid::Uuid::new_v4(),
        saga_name: "running_saga".into(),
        status: SagaStatus::Running,
        next_step_index: 0,
        completed: Vec::new(),
        last_input: serde_json::json!({}),
    };
    let completed = SagaProgress {
        saga_id: uuid::Uuid::new_v4(),
        saga_name: "completed_saga".into(),
        status: SagaStatus::Running,
        next_step_index: 0,
        completed: Vec::new(),
        last_input: serde_json::json!({}),
    };

    store.save_progress(&running).await.unwrap();
    store.save_progress(&completed).await.unwrap();
    store.mark_complete(completed.saga_id).await.unwrap();

    let incomplete = store.load_incomplete().await.unwrap();
    assert_eq!(incomplete.len(), 1);
    assert_eq!(incomplete[0].saga_id, running.saga_id);
}
