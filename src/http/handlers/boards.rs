use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::models::{Board, Ticket, TicketStatus};

#[laravel::input(fills = Board)]
#[validate(anyone)]
pub struct NewBoard {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub description: Option<String>,
}

#[laravel::input(fills = Board)]
#[validate(anyone)]
pub struct EditBoard {
    #[validate(required, max_length(255))]
    pub title: Sometimes<String>,
    #[validate(max_length(500))]
    pub description: Sometimes<Option<String>>,
}

#[derive(Serialize)]
pub struct BoardView {
    #[serde(flatten)]
    board: Board,
    columns: Vec<Column>,
}

#[derive(Serialize)]
struct Column {
    status: TicketStatus,
    label: &'static str,
    count: usize,
    wip_limit: Option<usize>,
    over_limit: bool,
    tickets: Vec<Ticket>,
}

/// A board in the boards list, with how much is waiting and how much is being worked on.
#[derive(Serialize)]
pub struct BoardSummary {
    #[serde(flatten)]
    board: Board,
    todo_count: usize,
    progress_count: usize,
}

pub async fn index() -> laravel::Result<Json<Vec<BoardSummary>>> {
    let boards = Board::query().order_by(Board::id).get().await?;
    let tickets = Ticket::query().get().await?;

    let count = |board: &Board, status: TicketStatus| {
        tickets.iter().filter(|t| t.board_id == board.id && t.status == status).count()
    };
    let summaries = boards
        .into_iter()
        .map(|board| BoardSummary {
            todo_count: count(&board, TicketStatus::Todo),
            progress_count: count(&board, TicketStatus::Progress),
            board,
        })
        .collect();

    Ok(Json(summaries))
}

pub async fn store(Valid(input): Valid<NewBoard>) -> laravel::Result<(StatusCode, Json<Board>)> {
    let board = create!(Board { ..input }).await?;

    Ok((StatusCode::CREATED, Json(board)))
}

pub async fn show(board: Board) -> laravel::Result<Json<BoardView>> {
    let tickets = board
        .tickets()
        .order_by(Ticket::status_changed_at)
        .order_by(Ticket::id)
        .get()
        .await?;

    Ok(Json(BoardView {
        board,
        columns: columns(tickets),
    }))
}

pub async fn update(mut board: Board, Valid(input): Valid<EditBoard>) -> laravel::Result<Json<Board>> {
    update!(board { ..input }).await?;

    Ok(Json(board))
}

// Tickets arrive ordered by when they entered their column, so a moved ticket lands at the bottom...
fn columns(tickets: Vec<Ticket>) -> Vec<Column> {
    TicketStatus::ALL
        .into_iter()
        .map(|status| {
            let tickets: Vec<Ticket> = tickets.iter().filter(|t| t.status == status).cloned().collect();
            let wip_limit = status.wip_limit();

            Column {
                status,
                label: status.label(),
                count: tickets.len(),
                wip_limit,
                over_limit: wip_limit.is_some_and(|limit| tickets.len() > limit),
                tickets,
            }
        })
        .collect()
}
