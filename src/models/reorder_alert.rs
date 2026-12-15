use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    Open,
    Acknowledged,
    Resolved,
}

#[model]
pub struct ReorderAlert {
    pub id: u64,
    pub product_id: u64,
    pub triggered_at: Timestamp,
    pub suggested_quantity: i32,
    pub status: AlertStatus,
    pub resolved_by: Option<u64>,
    pub resolved_at: Option<Timestamp>,

    #[belongs_to]
    pub product: BelongsTo<Product>,
    #[belongs_to(foreign_key = "resolved_by")]
    pub resolver: BelongsTo<Option<User>>,
}

pub struct ReorderAlertPolicy;

#[policy]
impl ReorderAlertPolicy {
    pub fn resolve(user: &User) -> bool {
        user.is_admin()
    }
}
