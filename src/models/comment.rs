use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Actor, Ticket};

#[model]
pub struct Comment {
    pub id: i64,
    pub ticket_id: i64,
    pub body: String,
    #[default]
    pub author: Actor,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub ticket: BelongsTo<Ticket>,
}
