//! Shows saga steps that call out to real HTTP services, closer to an
//! actual microservices deployment than an in-process toy example.
//!
//! Requires the `http` feature: cargo run --example multi_service_http_saga --features http

#[cfg(feature = "http")]
mod demo {
    use async_trait::async_trait;
    use sagacore::state::MemoryStateStore;
    use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
    use serde::{Deserialize, Serialize};
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum HttpStepError {
        #[error("http request failed: {0}")]
        Request(#[from] reqwest::Error),
        #[error("service returned error status: {0}")]
        Status(reqwest::StatusCode),
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PaymentRequest {
        pub account_id: String,
        pub amount_cents: u64,
    }

    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct PaymentReceipt {
        pub request: PaymentRequest,
        pub transaction_id: String,
    }

    /// Calls a real payment-service endpoint to charge an account.
    pub struct ChargeViaHttp {
        pub client: reqwest::Client,
        pub base_url: String,
    }

    #[async_trait]
    impl SagaStep for ChargeViaHttp {
        type Input = PaymentRequest;
        type Output = PaymentReceipt;
        type Error = HttpStepError;

        fn name(&self) -> &str {
            "charge_via_http"
        }

        async fn execute(&self, request: PaymentRequest) -> Result<PaymentReceipt, HttpStepError> {
            let response = self
                .client
                .post(format!("{}/charges", self.base_url))
                .json(&request)
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(HttpStepError::Status(response.status()));
            }

            let transaction_id: String = response.json().await?;
            Ok(PaymentReceipt {
                request,
                transaction_id,
            })
        }

        async fn compensate(&self, receipt: PaymentReceipt) -> Result<(), HttpStepError> {
            let response = self
                .client
                .post(format!(
                    "{}/charges/{}/refund",
                    self.base_url, receipt.transaction_id
                ))
                .send()
                .await?;

            if !response.status().is_success() {
                return Err(HttpStepError::Status(response.status()));
            }
            Ok(())
        }
    }

    pub async fn run() {
        let saga = SagaBuilder::new("http_payment_saga")
            .step(ChargeViaHttp {
                client: reqwest::Client::new(),
                base_url: "http://localhost:8080".into(),
            })
            .build();

        let executor = SagaExecutor::new(saga, MemoryStateStore::new());

        let request = PaymentRequest {
            account_id: "acct-1".into(),
            amount_cents: 1000,
        };

        match executor.run::<_, PaymentReceipt>(request).await {
            Ok(receipt) => println!("payment saga completed: {:?}", receipt),
            Err(err) => eprintln!("payment saga failed: {err}"),
        }
    }
}

#[cfg(feature = "http")]
#[tokio::main]
async fn main() {
    demo::run().await;
}

#[cfg(not(feature = "http"))]
fn main() {
    eprintln!("this example requires the `http` feature: cargo run --example multi_service_http_saga --features http");
}
