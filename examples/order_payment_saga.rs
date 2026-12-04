//! The canonical sagacore example: reserve inventory -> charge payment ->
//! ship order, with a compensating action for each step.
//!
//! Run with: cargo run --example order_payment_saga

use async_trait::async_trait;
use sagacore::state::MemoryStateStore;
use sagacore::{SagaBuilder, SagaExecutor, SagaStep};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{0}")]
struct DemoError(String);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OrderRequest {
    order_id: String,
    sku: String,
    quantity: u32,
    amount_cents: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Reservation {
    order: OrderRequest,
    reservation_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Charge {
    reservation: Reservation,
    charge_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Shipment {
    charge: Charge,
    tracking_id: String,
}

struct ReserveInventory;

#[async_trait]
impl SagaStep for ReserveInventory {
    type Input = OrderRequest;
    type Output = Reservation;
    type Error = DemoError;

    fn name(&self) -> &str {
        "reserve_inventory"
    }

    async fn execute(&self, order: OrderRequest) -> Result<Reservation, DemoError> {
        println!(
            "reserving {} x {} for order {}",
            order.quantity, order.sku, order.order_id
        );
        Ok(Reservation {
            reservation_id: format!("resv-{}", order.order_id),
            order,
        })
    }

    async fn compensate(&self, reservation: Reservation) -> Result<(), DemoError> {
        println!("releasing reservation {}", reservation.reservation_id);
        Ok(())
    }
}

struct ChargePayment;

#[async_trait]
impl SagaStep for ChargePayment {
    type Input = Reservation;
    type Output = Charge;
    type Error = DemoError;

    fn name(&self) -> &str {
        "charge_payment"
    }

    async fn execute(&self, reservation: Reservation) -> Result<Charge, DemoError> {
        println!(
            "charging {} cents for order {}",
            reservation.order.amount_cents, reservation.order.order_id
        );
        Ok(Charge {
            charge_id: format!("charge-{}", reservation.order.order_id),
            reservation,
        })
    }

    async fn compensate(&self, charge: Charge) -> Result<(), DemoError> {
        println!("refunding charge {}", charge.charge_id);
        Ok(())
    }
}

struct ShipOrder;

#[async_trait]
impl SagaStep for ShipOrder {
    type Input = Charge;
    type Output = Shipment;
    type Error = DemoError;

    fn name(&self) -> &str {
        "ship_order"
    }

    async fn execute(&self, charge: Charge) -> Result<Shipment, DemoError> {
        println!("shipping order {}", charge.reservation.order.order_id);
        Ok(Shipment {
            tracking_id: format!("track-{}", charge.reservation.order.order_id),
            charge,
        })
    }

    async fn compensate(&self, shipment: Shipment) -> Result<(), DemoError> {
        println!("cancelling shipment {}", shipment.tracking_id);
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let saga = SagaBuilder::new("order_payment_saga")
        .step(ReserveInventory)
        .step(ChargePayment)
        .step(ShipOrder)
        .build();

    let executor = SagaExecutor::new(saga, MemoryStateStore::new());

    let order = OrderRequest {
        order_id: "order-123".into(),
        sku: "widget".into(),
        quantity: 2,
        amount_cents: 2500,
    };

    match executor.run::<_, Shipment>(order).await {
        Ok(shipment) => println!("saga completed: {:?}", shipment),
        Err(err) => eprintln!("saga failed: {err}"),
    }
}
