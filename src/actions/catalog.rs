use laravel::validation::invalid;

use crate::models::{Category, Product, Supplier};

pub async fn delete_supplier(supplier: Supplier) -> laravel::Result<()> {
    if Product::query()
        .filter(Product::supplier_id.eq(supplier.id))
        .exists()
        .await?
    {
        invalid!(supplier => "This supplier still has products.");
    }

    supplier.delete().await
}

pub async fn delete_category(category: Category) -> laravel::Result<()> {
    if Product::query()
        .filter(Product::category_id.eq(category.id))
        .exists()
        .await?
    {
        invalid!(category => "This category still has products.");
    }

    category.delete().await
}
