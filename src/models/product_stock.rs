use laravel::model::model;
use laravel::numeric::Decimal;

/// A read-only view of each product with its stock level and reorder point.
#[model(table = "product_stock")]
pub struct ProductStock {
    #[key]
    pub product_id: u64,
    pub sku: String,
    pub name: String,
    pub category_name: String,
    pub supplier_name: String,
    pub lead_time_days: i32,
    pub reorder_quantity: i32,
    pub current_quantity: i32,
    pub avg_daily_sales: Decimal,
    pub suggested_reorder_point: i32,
    pub reorder_point: i32,
    pub is_low: bool,
}
