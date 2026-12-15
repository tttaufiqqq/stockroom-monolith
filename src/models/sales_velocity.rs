use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

#[model(table = "sales_velocity")]
pub struct SalesVelocity {
    pub id: u64,
    pub product_id: u64,
    pub period_start: Date,
    pub period_end: Date,
    pub avg_daily_sales: Decimal,
}
