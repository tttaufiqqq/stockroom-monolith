use laravel::model::model;

#[model]
pub struct Supplier {
    pub id: u64,
    pub name: String,
    pub contact_email: String,
    pub contact_phone: String,
    pub lead_time_days: i32,
}
