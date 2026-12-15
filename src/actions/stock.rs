use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::reorder;
use crate::models::{StockLevel, StockTransaction, StockTransactionPolicy, TransactionType, User};

/// Authorize, sign and record a movement entered by a user. Only admins may adjust.
pub async fn record_movement(
    user: &Authenticated<User>,
    product_id: u64,
    kind: TransactionType,
    quantity: i32,
    reference_note: Option<String>,
) -> laravel::Result<()> {
    if kind == TransactionType::Adjustment {
        user.authorize(StockTransactionPolicy::adjust, ()).await?;
    }

    let quantity = signed_quantity(kind, quantity)?;

    record(product_id, user, kind, quantity, reference_note).await
}

/// Append a signed quantity to the ledger and raise a reorder alert if it leaves the product low.
pub async fn record(
    product_id: u64,
    user: &User,
    kind: TransactionType,
    quantity: i32,
    reference_note: Option<String>,
) -> laravel::Result<()> {
    let user_id = user.id;

    db::transaction(async |_| {
        let level = StockLevel::query()
            .filter(StockLevel::product_id.eq(product_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if level.current_quantity + quantity < 0 {
            let available = level.current_quantity;

            invalid!(quantity => format!("Only {available} in stock."));
        }

        create!(StockTransaction {
            product_id: product_id,
            kind: kind,
            quantity: quantity,
            reference_note: reference_note.clone(),
            created_by: user_id,
        })
        .await?;

        reorder::raise_alerts().await
    })
    .await
}

/// Only adjustments are entered with a sign; the type decides it for everything else.
fn signed_quantity(kind: TransactionType, quantity: i32) -> laravel::Result<i32> {
    match kind {
        TransactionType::Adjustment if quantity == 0 => {
            invalid!(quantity => "Enter a quantity other than zero.")
        }
        TransactionType::Adjustment => Ok(quantity),
        _ if quantity <= 0 => invalid!(quantity => "Enter a quantity above zero."),
        TransactionType::Sale => Ok(-quantity),
        TransactionType::Restock | TransactionType::Return => Ok(quantity),
    }
}
