use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Ticket;

#[model]
pub struct Board {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub tickets: HasMany<Ticket>,
}
