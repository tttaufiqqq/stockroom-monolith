use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::{catalog, reorder};
use crate::models::{CatalogPolicy, Supplier, User};

#[laravel::input(fills = Supplier)]
#[validate(authorize(CatalogPolicy::manage))]
pub struct SupplierInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255))]
    contact_email: String,
    #[validate(required, max_length(50))]
    contact_phone: String,
    #[validate(required, min_value(0), max_value(365))]
    lead_time_days: i32,
}

pub async fn index() -> laravel::Result<Page> {
    let suppliers = Supplier::query().order_by(Supplier::name.asc()).get().await?;

    Ok(inertia::render("Suppliers", props! { suppliers }))
}

pub async fn store(Valid(input): Valid<SupplierInput>) -> laravel::Result<Redirect> {
    create!(Supplier { ..input }).await?;

    inertia::flash("toast", "Supplier added.")?;

    Ok(Redirect::back())
}

pub async fn update(mut supplier: Supplier, Valid(input): Valid<SupplierInput>) -> laravel::Result<Redirect> {
    update!(supplier { ..input }).await?;

    // A new lead time moves every reorder point that depends on it...
    reorder::raise_alerts().await?;
    inertia::flash("toast", "Supplier saved.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, supplier: Supplier) -> laravel::Result<Redirect> {
    user.authorize(CatalogPolicy::manage, ()).await?;

    catalog::delete_supplier(supplier).await?;
    inertia::flash("toast", "Supplier deleted.")?;

    Ok(Redirect::back())
}
