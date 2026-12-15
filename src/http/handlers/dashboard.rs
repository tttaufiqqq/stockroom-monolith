use laravel::inertia::{self, Page, props};

use crate::models::{Category, ProductStock, Supplier};

#[laravel::auth::page(home)]
pub async fn show() -> laravel::Result<Page> {
    let products = ProductStock::query().order_by(ProductStock::name.asc()).get().await?;

    // The add-product modal needs these lists.
    let categories = Category::query().order_by(Category::name.asc()).get().await?;
    let suppliers = Supplier::query().order_by(Supplier::name.asc()).get().await?;

    Ok(inertia::render("Dashboard", props! { products, categories, suppliers }))
}
