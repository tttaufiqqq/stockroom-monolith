use laravel::model::model;
use laravel::time::Timestamp;

/// Maintained by database triggers; the application only reads it.
#[model]
pub struct StockLevel {
    #[key]
    pub product_id: u64,
    pub current_quantity: i32,
    pub last_updated: Timestamp,
}
