use laravel::auth::policy;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Product {
    pub id: u64,
    pub sku: String,
    pub name: String,
    pub category_id: u64,
    pub supplier_id: u64,
    pub unit_cost: Decimal,
    pub unit_price: Decimal,
    pub reorder_point_override: Option<i32>,
    pub reorder_quantity: i32,
    pub created_at: Timestamp,
}

/// Who may change products, suppliers, and categories.
pub struct CatalogPolicy;

#[policy]
impl CatalogPolicy {
    pub fn manage(user: &User) -> bool {
        user.is_admin()
    }
}
