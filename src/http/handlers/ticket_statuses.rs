use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Actor, EventAction, Ticket, TicketStatus};

#[laravel::input]
#[validate(anyone)]
pub struct MoveTicket {
    pub status: TicketStatus,
    #[serde(default)]
    pub actor: Actor,
}

pub async fn update(mut ticket: Ticket, Valid(input): Valid<MoveTicket>) -> laravel::Result<Json<Ticket>> {
    if ticket.status == input.status {
        return Ok(Json(ticket));
    }

    let change = format!("{} → {}", ticket.status.label(), input.status.label());

    db::transaction(async |_| {
        update!(ticket {
            status: input.status,
            status_changed_at: laravel::now(),
        })
        .await?;
        ticket.record(input.actor, EventAction::Moved, Some(change)).await?;

        Ok(())
    })
    .await?;

    Ok(Json(ticket))
}
