use app::models::{Product, StockTransaction, TransactionType, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_do_not_carry_other_users_details(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let staff = User::factory().create().await?;
    app.seed(app::seeders::database).await;
    let product = Product::query().first_or_fail().await?;
    create!(StockTransaction {
        product_id: product.id,
        kind: TransactionType::Restock,
        quantity: 1,
        created_by: admin.id,
    })
    .await?;

    app.get(format!("/products/{}", product.id))
        .acting_as(&staff)
        .await
        .assert_inertia()
        .has("transactions.data.0.author.name")
        .missing("transactions.data.0.author.email")
        .missing("transactions.data.0.author.role")
        .missing("auth.user.email");

    Ok(())
}

#[laravel::test]
async fn one_address_cannot_try_many_accounts(app: Application) {
    for attempt in 0..20 {
        app.post("/login")
            .form([
                ("email", format!("user{attempt}@example.com").as_str()),
                ("password", "guess"),
            ])
            .await
            .assert_redirect();
    }

    app.post("/login")
        .form([("email", "another@example.com"), ("password", "guess")])
        .await
        .assert_status(429);
}

#[laravel::test]
async fn a_password_can_be_set_from_the_console(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("user:password {}", user.email))
        .expects_password("New password", "a-much-longer-secret")
        .await
        .assert_successful();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a-much-longer-secret")])
        .await
        .assert_redirect_to("/");

    Ok(())
}
