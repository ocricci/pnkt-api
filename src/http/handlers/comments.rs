use laravel::db;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Actor, Comment, EventAction, Ticket};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct NewComment {
    #[validate(required, max_length(10000))]
    pub body: String,
    #[serde(default)]
    pub author: Actor,
}

pub async fn index(ticket: Ticket) -> laravel::Result<Json<Vec<Comment>>> {
    let comments = ticket
        .comments()
        .order_by(Comment::created_at)
        .order_by(Comment::id)
        .get()
        .await?;

    Ok(Json(comments))
}

pub async fn store(ticket: Ticket, Valid(input): Valid<NewComment>) -> laravel::Result<(StatusCode, Json<Comment>)> {
    let comment = db::transaction(async |_| {
        let comment = create!(ticket.comments() { ..input }).await?;
        ticket.record(comment.author, EventAction::Commented, None).await?;

        Ok(comment)
    })
    .await?;

    Ok((StatusCode::CREATED, Json(comment)))
}
