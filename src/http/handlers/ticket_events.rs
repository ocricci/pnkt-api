use laravel::prelude::*;

use crate::models::{Ticket, TicketEvent};

pub async fn index(ticket: Ticket) -> laravel::Result<Json<Vec<TicketEvent>>> {
    let events = ticket
        .events()
        .order_by(TicketEvent::created_at.desc())
        .order_by(TicketEvent::id.desc())
        .get()
        .await?;

    Ok(Json(events))
}
