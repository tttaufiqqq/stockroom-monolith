use laravel::model::model;

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
}
