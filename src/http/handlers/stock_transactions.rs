use laravel::inertia;
use laravel::prelude::*;

use crate::actions::stock;
use crate::models::{Product, TransactionType, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StockMovement {
    pub kind: TransactionType,
    #[validate(required, min_value(-1000000), max_value(1000000))]
    pub quantity: i32,
    #[validate(max_length(255))]
    pub reference_note: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    product: Product,
    Valid(movement): Valid<StockMovement>,
) -> laravel::Result<Redirect> {
    stock::record_movement(
        &user,
        product.id,
        movement.kind,
        movement.quantity,
        movement.reference_note,
    )
    .await?;

    inertia::flash("toast", "Stock updated.")?;

    Ok(Redirect::back())
}
