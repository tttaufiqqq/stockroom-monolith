use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::actions::reorder;
use crate::models::{CatalogPolicy, Category, Product, ProductStock, SalesVelocity, StockTransaction, Supplier, User};

#[laravel::input(fills = Product)]
pub struct ProductInput {
    #[validate(required, max_length(64))]
    sku: String,
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, exists(Category::id))]
    category_id: u64,
    #[validate(required, exists(Supplier::id))]
    supplier_id: u64,
    #[validate(required, min_value(0), max_value(1000000))]
    unit_cost: Decimal,
    #[validate(required, min_value(0), max_value(1000000))]
    unit_price: Decimal,
    #[validate(min_value(0), max_value(1000000))]
    reorder_point_override: Option<i32>,
    #[validate(required, min_value(1), max_value(1000000))]
    reorder_quantity: i32,
}

impl ValidatesRequest for ProductInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<User>().await? else {
            return Ok(false);
        };

        user.authorize(CatalogPolicy::manage, ()).await?;

        Ok(true)
    }

    // Creating has no `product` in the route, so the ignore can't be declared on the field...
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let editing: Option<u64> = request.route("product").and_then(|id| id.parse().ok());

        let unique = match editing {
            Some(id) => Rule::unique(Product::sku).ignore(id),
            None => Rule::unique(Product::sku),
        };

        Ok(rules.field("sku", [unique]))
    }
}

pub async fn show(product: Product) -> laravel::Result<Page> {
    let stock = ProductStock::find_or_fail(product.id).await?;

    let transactions = StockTransaction::query()
        .with(StockTransaction::author)
        .filter(StockTransaction::product_id.eq(product.id))
        .order_by(StockTransaction::created_at.desc())
        .order_by(StockTransaction::id.desc())
        .paginate(10)
        .await?;

    let velocity = SalesVelocity::query()
        .filter(SalesVelocity::product_id.eq(product.id))
        .order_by(SalesVelocity::period_end.desc())
        .limit(7)
        .get()
        .await?;

    // The edit modal needs these lists.
    let categories = Category::query().order_by(Category::name.asc()).get().await?;
    let suppliers = Supplier::query().order_by(Supplier::name.asc()).get().await?;

    Ok(inertia::render(
        "Products/Show",
        props! { product, stock, transactions, velocity, categories, suppliers },
    ))
}

pub async fn store(Valid(input): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let product = create!(Product { ..input }).await?;

    reorder::raise_alerts().await?;
    inertia::flash("toast", "Product added.")?;

    Ok(redirect!(show, &product))
}

pub async fn update(mut product: Product, Valid(input): Valid<ProductInput>) -> laravel::Result<Redirect> {
    update!(product { ..input }).await?;

    reorder::raise_alerts().await?;
    inertia::flash("toast", "Product saved.")?;

    Ok(redirect!(show, &product))
}
