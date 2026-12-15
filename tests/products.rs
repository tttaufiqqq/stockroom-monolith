use app::models::{Category, Supplier, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_admin_can_add_a_product_in_the_ui(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let category = create!(Category { name: "Drinks" }).await?;
    let supplier = create!(Supplier {
        name: "Metro",
        contact_email: "orders@metro.example",
        contact_phone: "555-0101",
        lead_time_days: 4,
    })
    .await?;

    app.post("/products")
        .acting_as(&admin)
        .json(json!({
            "sku": "DRK-1", "name": "Water", "category_id": category.id, "supplier_id": supplier.id,
            "unit_cost": "1.00", "unit_price": "2.00", "reorder_quantity": 40
        }))
        .await
        .assert_redirect();

    app.assert_database_count("products", 1).await;

    Ok(())
}

#[laravel::test]
async fn staff_cannot_add_a_product(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;

    app.post("/products")
        .acting_as(&staff)
        .json(json!({ "sku": "DRK-1", "name": "Water" }))
        .await
        .assert_forbidden();

    Ok(())
}
