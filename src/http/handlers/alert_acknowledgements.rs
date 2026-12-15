use laravel::inertia;
use laravel::prelude::*;

use crate::actions::reorder;
use crate::models::ReorderAlert;

pub async fn store(mut reorder_alert: ReorderAlert) -> laravel::Result<Redirect> {
    if reorder::acknowledge(&mut reorder_alert).await? {
        inertia::flash("toast", "Alert acknowledged.")?;
    }

    Ok(Redirect::back())
}
