use laravel::inertia;
use laravel::prelude::*;

use crate::actions::reorder;
use crate::models::{ReorderAlert, ReorderAlertPolicy, User};

pub async fn store(user: Authenticated<User>, mut reorder_alert: ReorderAlert) -> laravel::Result<Redirect> {
    user.authorize(ReorderAlertPolicy::resolve, ()).await?;

    if reorder::resolve(&mut reorder_alert, &user).await? {
        inertia::flash("toast", "Alert resolved.")?;
    }

    Ok(Redirect::back())
}
