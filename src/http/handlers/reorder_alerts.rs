use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{AlertStatus, ReorderAlert};

#[laravel::query]
pub struct AlertFilter {
    pub status: Option<AlertStatus>,
}

pub async fn index(Query(filter): Query<AlertFilter>) -> laravel::Result<Page> {
    let status = filter.status.unwrap_or(AlertStatus::Open);

    let alerts = ReorderAlert::query()
        .with((ReorderAlert::product, ReorderAlert::resolver))
        .filter(ReorderAlert::status.eq(status))
        .order_by(ReorderAlert::triggered_at.desc())
        .order_by(ReorderAlert::id.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render("Alerts", props! { alerts, status }))
}
