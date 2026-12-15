use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionType {
    Sale,
    Restock,
    Adjustment,
    Return,
}

#[model]
pub struct StockTransaction {
    pub id: u64,
    pub product_id: u64,
    #[column("type")]
    pub kind: TransactionType,
    pub quantity: i32,
    pub reference_note: Option<String>,
    pub created_by: u64,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "created_by")]
    pub author: BelongsTo<User>,
}

pub struct StockTransactionPolicy;

#[policy]
impl StockTransactionPolicy {
    pub fn adjust(user: &User) -> bool {
        user.is_admin()
    }
}
