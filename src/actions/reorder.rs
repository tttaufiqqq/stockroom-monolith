use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{AlertStatus, ReorderAlert, User};

const VELOCITY_DAYS: i32 = 30;

/// The nightly job: recompute sales velocity, then alert on anything now at its reorder point.
pub async fn refresh() -> laravel::Result<()> {
    refresh_velocity().await?;
    raise_alerts().await
}

/// Average the sales of the last 30 full days.
pub async fn refresh_velocity() -> laravel::Result<()> {
    let until = laravel::time::today();
    let since = until.minus(30.days());
    let days = VELOCITY_DAYS;

    db::query!(
        "INSERT INTO sales_velocity (product_id, period_start, period_end, avg_daily_sales)
        SELECT p.id, {since}::date, {until}::date, COALESCE(SUM(-t.quantity), 0)::numeric / {days}::int
        FROM products p
        LEFT JOIN stock_transactions t ON t.product_id = p.id AND t.type = 'sale'
            AND t.created_at >= {since}::date AND t.created_at < {until}::date
        GROUP BY p.id
        ON CONFLICT (product_id, period_start, period_end)
        DO UPDATE SET avg_daily_sales = excluded.avg_daily_sales"
    )
    .statement()
    .await?;

    Ok(())
}

/// Open an alert for each low product that doesn't already have an unresolved one.
pub async fn raise_alerts() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    db::query!(
        "INSERT INTO reorder_alerts (product_id, triggered_at, suggested_quantity, status)
        SELECT product_id, {now}, reorder_quantity, 'open' FROM product_stock WHERE is_low
        ON CONFLICT DO NOTHING"
    )
    .statement()
    .await?;

    Ok(())
}

/// Returns whether the alert changed; one that is already acknowledged or resolved is left alone.
pub async fn acknowledge(alert: &mut ReorderAlert) -> laravel::Result<bool> {
    if alert.status != AlertStatus::Open {
        return Ok(false);
    }

    update!(alert {
        status: AlertStatus::Acknowledged
    })
    .await?;

    Ok(true)
}

/// Returns whether the alert changed. The caller checks that the user may resolve.
pub async fn resolve(alert: &mut ReorderAlert, user: &User) -> laravel::Result<bool> {
    if alert.status == AlertStatus::Resolved {
        return Ok(false);
    }

    update!(alert {
        status: AlertStatus::Resolved,
        resolved_by: user.id,
        resolved_at: laravel::now(),
    })
    .await?;

    Ok(true)
}
