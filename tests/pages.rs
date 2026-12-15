use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_log_in(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn every_page_renders_for_an_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    app.seed(app::seeders::database).await;
    let product = app::models::Product::query().first_or_fail().await?;

    for (url, component) in [
        ("/".to_owned(), "Dashboard"),
        (format!("/products/{}", product.id), "Products/Show"),
        ("/alerts".to_owned(), "Alerts"),
        ("/suppliers".to_owned(), "Suppliers"),
        ("/categories".to_owned(), "Categories"),
    ] {
        app.get(&url)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .component(component);
    }

    app.get(format!("/products/{}", product.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has("transactions.data.0.kind")
        .has("transactions.data.0.author.name")
        .has("transactions.next_page_url")
        .has("categories.0.name")
        .has("suppliers.0.name");

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has("categories.0.name")
        .has("suppliers.0.name");

    Ok(())
}

#[laravel::test]
async fn staff_cannot_manage_the_catalog(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;

    app.post("/products")
        .acting_as(&staff)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.post("/categories")
        .acting_as(&staff)
        .json(json!({ "name": "Toys" }))
        .await
        .assert_forbidden();
    app.assert_database_empty("categories").await;

    Ok(())
}
