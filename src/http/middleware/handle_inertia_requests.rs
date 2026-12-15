use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AlertStatus, CatalogPolicy, ReorderAlert, ReorderAlertPolicy, StockTransactionPolicy, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        let open_alerts = match user {
            Some(_) => {
                ReorderAlert::query()
                    .filter(ReorderAlert::status.eq(AlertStatus::Open))
                    .count()
                    .await?
            }
            None => 0,
        };

        let account = user.map(|user| json!({ "name": user.name, "role": user.role }));

        let can = json!({
            "manageCatalog": request.can(CatalogPolicy::manage, ()).await?,
            "adjustStock": request.can(StockTransactionPolicy::adjust, ()).await?,
            "resolveAlerts": request.can(ReorderAlertPolicy::resolve, ()).await?,
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({ "user": account, "can": can }),
            openAlerts => open_alerts,
        })
    }

    // Keeps the Back button from showing pages after logout...
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
