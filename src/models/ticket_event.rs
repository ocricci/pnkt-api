use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Ticket;

/// Who works on the board: its single person, or the AI assistant...
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum Actor {
    #[default]
    Oc,
    Ai,
}

impl Actor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Oc => "OC",
            Self::Ai => "AI",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EventAction {
    Created,
    Renamed,
    Tagged,
    Assigned,
    DescriptionEdited,
    Moved,
    Commented,
}

#[model]
pub struct TicketEvent {
    pub id: i64,
    pub ticket_id: i64,
    pub actor: Actor,
    pub action: EventAction,
    pub change: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub ticket: BelongsTo<Ticket>,
}
