use app::actions::reorder;
use app::models::{AlertStatus, Category, Product, ReorderAlert, StockLevel, Supplier, User};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

async fn product() -> laravel::Result<Product> {
    let category = create!(Category { name: "Drinks" }).await?;
    let supplier = create!(Supplier {
        name: "Metro",
        contact_email: "orders@metro.example",
        contact_phone: "555-0101",
        lead_time_days: 4,
    })
    .await?;

    create!(Product {
        sku: "DRK-1",
        name: "Water",
        category_id: category.id,
        supplier_id: supplier.id,
        unit_cost: Decimal::from(1),
        unit_price: Decimal::from(2),
        reorder_point_override: 5,
        reorder_quantity: 40,
    })
    .await
}

async fn move_stock(app: &Application, user: &User, product: &Product, kind: &str, quantity: &str) {
    app.post(format!("/products/{}/transactions", product.id))
        .acting_as(user)
        .json(json!({ "kind": kind, "quantity": quantity, "reference_note": "" }))
        .await;
}

async fn quantity(product: &Product) -> laravel::Result<i32> {
    Ok(StockLevel::find_or_fail(product.id).await?.current_quantity)
}

#[laravel::test]
async fn stock_is_the_sum_of_the_ledger(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = product().await?;

    move_stock(&app, &user, &product, "restock", "20").await;
    move_stock(&app, &user, &product, "sale", "8").await;
    move_stock(&app, &user, &product, "return", "1").await;

    assert_eq!(quantity(&product).await?, 13);
    app.assert_database_count("stock_transactions", 3).await;

    Ok(())
}

#[laravel::test]
async fn a_sale_cannot_exceed_the_stock_on_hand(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = product().await?;
    move_stock(&app, &user, &product, "restock", "3").await;

    app.post(format!("/products/{}/transactions", product.id))
        .acting_as(&user)
        .json(json!({ "kind": "sale", "quantity": "4" }))
        .await
        .assert_invalid(&["quantity"]);

    assert_eq!(quantity(&product).await?, 3);

    Ok(())
}

#[laravel::test]
async fn only_admins_may_adjust_stock(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let product = product().await?;

    app.post(format!("/products/{}/transactions", product.id))
        .acting_as(&staff)
        .json(json!({ "kind": "adjustment", "quantity": "5" }))
        .await
        .assert_forbidden();

    move_stock(&app, &admin, &product, "adjustment", "5").await;

    assert_eq!(quantity(&product).await?, 5);

    Ok(())
}

#[laravel::test]
async fn running_low_raises_a_single_alert_until_it_is_resolved(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let admin = User::factory().admin().create().await?;
    let product = product().await?;

    move_stock(&app, &staff, &product, "restock", "10").await;
    app.assert_database_empty("reorder_alerts").await;

    move_stock(&app, &staff, &product, "sale", "5").await;
    move_stock(&app, &staff, &product, "sale", "1").await;
    app.assert_database_count("reorder_alerts", 1).await;

    let alert = ReorderAlert::query().first_or_fail().await?;
    assert_eq!(alert.suggested_quantity, 40);

    let resolution = format!("/alerts/{}/resolution", alert.id);
    app.post(&resolution).acting_as(&staff).await.assert_forbidden();
    app.post(&resolution).acting_as(&admin).await.assert_redirect();

    let alert = ReorderAlert::find_or_fail(alert.id).await?;
    assert_eq!(alert.status, AlertStatus::Resolved);
    assert_eq!(alert.resolved_by, Some(admin.id));

    Ok(())
}

#[laravel::test]
async fn the_reorder_point_follows_sales_velocity_without_an_override(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = product().await?;
    db::query!("UPDATE products SET reorder_point_override = NULL")
        .statement()
        .await?;
    move_stock(&app, &user, &product, "restock", "100").await;
    move_stock(&app, &user, &product, "sale", "60").await;

    app.travel(1.days());
    reorder::refresh().await?;

    // 60 sold in 30 days is 2 a day, and 4 days of lead time plus half again is 12.
    app.assert_database_has("product_stock", json!({ "reorder_point": 12, "is_low": false }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_ledger_cannot_be_rewritten(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = product().await?;
    move_stock(&app, &user, &product, "restock", "10").await;

    assert!(db::query!("DELETE FROM stock_transactions").statement().await.is_err());

    Ok(())
}
