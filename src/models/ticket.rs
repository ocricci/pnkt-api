use laravel::model::{BelongsTo, HasMany, create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Actor, Board, Comment, EventAction, TicketEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Todo,
    Progress,
    Done,
}

impl TicketStatus {
    pub const ALL: [TicketStatus; 3] = [Self::Todo, Self::Progress, Self::Done];

    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "To Do",
            Self::Progress => "In Progress",
            Self::Done => "Done",
        }
    }

    pub fn wip_limit(self) -> Option<usize> {
        match self {
            Self::Progress => Some(3),
            _ => None,
        }
    }
}

#[model]
pub struct Ticket {
    pub id: i64,
    pub board_id: i64,
    pub title: String,
    pub description: Option<String>,
    pub tag: String,
    #[default]
    pub status: TicketStatus,
    #[default]
    pub ai: bool,
    #[default]
    pub assignee: Actor,
    pub status_changed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub board: BelongsTo<Board>,
    #[has_many]
    pub comments: HasMany<Comment>,
    #[has_many]
    pub events: HasMany<TicketEvent>,
}

impl Ticket {
    pub fn creator(&self) -> Actor {
        if self.ai { Actor::Ai } else { Actor::Oc }
    }

    pub async fn record(
        &self,
        actor: Actor,
        action: EventAction,
        change: Option<String>,
    ) -> laravel::Result<TicketEvent> {
        create!(self.events() { actor, action, change }).await
    }
}
