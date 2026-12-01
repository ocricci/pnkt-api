use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::{Actor, Board, Comment, EventAction, Ticket, TicketEvent, TicketStatus};

#[laravel::input(fills = Ticket)]
#[validate(anyone)]
pub struct NewTicket {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(20000))]
    pub description: Option<String>,
    #[validate(required, max_length(50))]
    pub tag: String,
    #[serde(default)]
    pub ai: bool,
}

#[laravel::input(fills = Ticket)]
#[validate(anyone)]
pub struct EditTicket {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(20000))]
    pub description: Sometimes<Option<String>>,
    #[validate(required, max_length(50))]
    pub tag: Sometimes<String>,
    pub assignee: Sometimes<Actor>,
    #[fill(skip)]
    #[serde(default)]
    pub actor: Actor,
}

pub async fn store(board: Board, Valid(input): Valid<NewTicket>) -> laravel::Result<(StatusCode, Json<Ticket>)> {
    let ticket = db::transaction(async |_| {
        let ticket = create!(board.tickets() {
            status_changed_at: laravel::now(),
            ..input
        })
        .await?;

        let creator = ticket.creator();
        ticket
            .record(creator, EventAction::Created, Some(TicketStatus::Todo.label().into()))
            .await?;
        ticket
            .record(creator, EventAction::Tagged, Some(ticket.tag.clone()))
            .await?;

        Ok(ticket)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(ticket)))
}

pub async fn show(mut ticket: Ticket) -> laravel::Result<Json<Ticket>> {
    ticket
        .load((
            Ticket::comments.query(|comments| comments.order_by(Comment::created_at).order_by(Comment::id)),
            Ticket::events.query(|events| {
                events
                    .order_by(TicketEvent::created_at.desc())
                    .order_by(TicketEvent::id.desc())
            }),
        ))
        .await?;

    Ok(Json(ticket))
}

pub async fn update(mut ticket: Ticket, Valid(input): Valid<EditTicket>) -> laravel::Result<Json<Ticket>> {
    let changes = changes(&ticket, &input);

    db::transaction(async |_| {
        update!(ticket { ..&input }).await?;

        for (action, change) in changes {
            ticket.record(input.actor, action, change).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(ticket))
}

pub async fn destroy(ticket: Ticket) -> laravel::Result<StatusCode> {
    ticket.delete().await?;

    Ok(StatusCode::NO_CONTENT)
}

fn changes(ticket: &Ticket, input: &EditTicket) -> Vec<(EventAction, Option<String>)> {
    let mut changes = Vec::new();

    if let Some(title) = input.title.present().filter(|title| **title != ticket.title) {
        changes.push((EventAction::Renamed, Some(title.clone())));
    }
    if input
        .description
        .present()
        .is_some_and(|description| *description != ticket.description)
    {
        changes.push((EventAction::DescriptionEdited, None));
    }
    if let Some(tag) = input.tag.present().filter(|tag| **tag != ticket.tag) {
        changes.push((EventAction::Tagged, Some(format!("{} → {tag}", ticket.tag))));
    }
    if let Some(assignee) = input
        .assignee
        .present()
        .filter(|assignee| **assignee != ticket.assignee)
    {
        changes.push((
            EventAction::Assigned,
            Some(format!("{} → {}", ticket.assignee.label(), assignee.label())),
        ));
    }

    changes
}
