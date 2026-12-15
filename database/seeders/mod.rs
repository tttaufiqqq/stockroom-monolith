use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions::reorder;
use crate::models::{Category, Product, StockTransaction, Supplier, TransactionType, User};

/// Demo data: two users, a small catalog, and a month of sales history.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // The demo users have a published password...
    if laravel::config().app.env.is_production() {
        laravel::abort!(403, "Demo data must not be seeded in production.");
    }

    let admin = create!(User::factory().admin() {
        name: "Ada Admin",
        email: "admin@example.com",
    })
    .await?;

    create!(User::factory() {
        name: "Sam Staff",
        email: "staff@example.com",
    })
    .await?;

    let drinks = create!(Category { name: "Drinks" }).await?;
    let snacks = create!(Category { name: "Snacks" }).await?;
    let household = create!(Category { name: "Household" }).await?;

    let wholesale = create!(Supplier {
        name: "Metro Wholesale",
        contact_email: "orders@metro.example",
        contact_phone: "555-0101",
        lead_time_days: 5,
    })
    .await?;
    let imports = create!(Supplier {
        name: "Coastal Imports",
        contact_email: "sales@coastal.example",
        contact_phone: "555-0102",
        lead_time_days: 14,
    })
    .await?;

    // SKU, name, category, supplier, cost and price in cents, opening stock, units sold a day.
    let catalog = [
        ("DRK-001", "Sparkling water 500ml", &drinks, &wholesale, 40, 120, 200, 6),
        ("DRK-002", "Cold brew coffee", &drinks, &imports, 180, 390, 90, 2),
        ("DRK-003", "Green tea bags (50)", &drinks, &imports, 250, 540, 60, 1),
        ("SNK-001", "Sea salt crisps", &snacks, &wholesale, 70, 180, 150, 4),
        ("SNK-002", "Dark chocolate bar", &snacks, &imports, 110, 260, 100, 3),
        ("HOU-001", "Dish soap 1L", &household, &wholesale, 150, 340, 45, 1),
        ("HOU-002", "Paper towels (6)", &household, &wholesale, 320, 690, 70, 2),
    ];

    for (sku, name, category, supplier, cost, price, opening, daily) in catalog {
        let product = create!(Product {
            sku: sku,
            name: name,
            category_id: category.id,
            supplier_id: supplier.id,
            unit_cost: Decimal::from(cost) / Decimal::from(100),
            unit_price: Decimal::from(price) / Decimal::from(100),
            reorder_quantity: daily * 30,
        })
        .await?;

        create!(StockTransaction {
            product_id: product.id,
            kind: TransactionType::Restock,
            quantity: opening,
            reference_note: "Opening stock",
            created_by: admin.id,
            created_at: laravel::now().minus(31.days()),
        })
        .await?;

        for days_ago in 1..=30 {
            create!(StockTransaction {
                product_id: product.id,
                kind: TransactionType::Sale,
                quantity: -daily,
                created_by: admin.id,
                created_at: laravel::now().minus(days_ago.days()),
            })
            .await?;
        }
    }

    reorder::refresh().await
}
