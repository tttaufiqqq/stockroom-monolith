use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::catalog;
use crate::models::{CatalogPolicy, Category, User};

#[laravel::input(fills = Category)]
#[validate(authorize(CatalogPolicy::manage))]
pub struct CategoryInput {
    #[validate(required, max_length(255), unique(Category::name))]
    name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name.asc()).get().await?;

    Ok(inertia::render("Categories", props! { categories }))
}

pub async fn store(Valid(input): Valid<CategoryInput>) -> laravel::Result<Redirect> {
    create!(Category { ..input }).await?;

    inertia::flash("toast", "Category added.")?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CatalogPolicy::manage, ()).await?;

    catalog::delete_category(category).await?;
    inertia::flash("toast", "Category deleted.")?;

    Ok(Redirect::back())
}
