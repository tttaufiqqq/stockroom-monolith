use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    alert_acknowledgements, alert_resolutions, categories, dashboard, products, reorder_alerts, sessions,
    stock_transactions, suppliers,
};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/", dashboard::show);

        route.post("/products", products::store);
        route.get("/products/{product}", products::show);
        route.put("/products/{product}", products::update);
        route.post("/products/{product}/transactions", stock_transactions::store);

        route.get("/alerts", reorder_alerts::index);
        route.post("/alerts/{reorder_alert}/acknowledgement", alert_acknowledgements::store);
        route.post("/alerts/{reorder_alert}/resolution", alert_resolutions::store);

        route.get("/suppliers", suppliers::index);
        route.post("/suppliers", suppliers::store);
        route.put("/suppliers/{supplier}", suppliers::update);
        route.delete("/suppliers/{supplier}", suppliers::destroy);

        route.get("/categories", categories::index);
        route.post("/categories", categories::store);
        route.delete("/categories/{category}", categories::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
