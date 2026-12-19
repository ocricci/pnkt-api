use app::models::{Board, Ticket};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn board() -> Board {
    create!(Board {
        title: "Product Roadmap"
    })
    .await
    .unwrap()
}

async fn ticket(board: &Board) -> Ticket {
    create!(board.tickets() {
        title: "Design the onboarding flow",
        tag: "Design",
        status_changed_at: laravel::now(),
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn a_board_can_be_created_and_renamed(app: Application) {
    let response = app
        .post("/api/boards")
        .json(json!({ "title": "Product Roadmap" }))
        .await;
    response.assert_created();
    let id = response.json()["id"].as_i64().unwrap();

    app.patch(format!("/api/boards/{id}"))
        .json(json!({ "title": "Q1 Roadmap" }))
        .await
        .assert_ok()
        .assert_json(json!({ "title": "Q1 Roadmap" }));
}

#[laravel::test]
async fn creating_a_ticket_logs_who_created_and_tagged_it(app: Application) {
    let board = board().await;

    let response = app
        .post(format!("/api/boards/{}/tickets", board.id))
        .json(json!({ "title": "Write API docs", "tag": "Docs", "ai": true }))
        .await;
    response
        .assert_created()
        .assert_json(json!({ "status": "todo", "ai": true }));
    let id = response.json()["id"].as_i64().unwrap();

    app.get(format!("/api/tickets/{id}/events"))
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_fragment(json!({ "actor": "AI", "action": "created", "change": "To Do" }))
        .assert_json_fragment(json!({ "actor": "AI", "action": "tagged", "change": "Docs" }));
}

#[laravel::test]
async fn a_ticket_needs_a_title_and_a_tag(app: Application) {
    let board = board().await;

    app.post(format!("/api/boards/{}/tickets", board.id))
        .json(json!({ "description": "No title" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["title", "tag"]);
}

#[laravel::test]
async fn the_board_groups_tickets_into_columns_in_arrival_order(app: Application) {
    let board = board().await;
    let first = ticket(&board).await;
    let second = ticket(&board).await;

    app.put(format!("/api/tickets/{}/status", first.id))
        .json(json!({ "status": "progress" }))
        .await
        .assert_ok();
    app.put(format!("/api/tickets/{}/status", first.id))
        .json(json!({ "status": "todo" }))
        .await
        .assert_ok();

    app.get(format!("/api/boards/{}", board.id))
        .await
        .assert_ok()
        .assert_json(json!({
            "title": "Product Roadmap",
            "columns": [
                { "status": "todo", "count": 2, "tickets": [{ "id": second.id }, { "id": first.id }] },
                { "status": "progress", "count": 0, "wip_limit": 3, "over_limit": false },
                { "status": "done", "count": 0, "wip_limit": null },
            ],
        }));
}

#[laravel::test]
async fn the_in_progress_column_reports_going_over_its_limit(app: Application) {
    let board = board().await;

    for _ in 0..4 {
        let ticket = ticket(&board).await;
        app.put(format!("/api/tickets/{}/status", ticket.id))
            .json(json!({ "status": "progress" }))
            .await
            .assert_ok();
    }

    app.get(format!("/api/boards/{}", board.id))
        .await
        .assert_json_path("columns.1.count", 4)
        .assert_json_path("columns.1.over_limit", true);
}

#[laravel::test]
async fn moving_a_ticket_logs_the_move(app: Application) {
    let ticket = ticket(&board().await).await;

    app.put(format!("/api/tickets/{}/status", ticket.id))
        .json(json!({ "status": "done" }))
        .await
        .assert_ok()
        .assert_json(json!({ "status": "done" }));

    app.get(format!("/api/tickets/{}/events", ticket.id))
        .await
        .assert_json(json!([{ "actor": "OC", "action": "moved", "change": "To Do → Done" }]));
}

#[laravel::test]
async fn moving_a_ticket_to_its_own_column_changes_nothing(app: Application) {
    let ticket = ticket(&board().await).await;

    app.put(format!("/api/tickets/{}/status", ticket.id))
        .json(json!({ "status": "todo" }))
        .await
        .assert_ok();

    app.assert_database_count("ticket_events", 0).await;
}

#[laravel::test]
async fn an_unknown_status_is_rejected(app: Application) {
    let ticket = ticket(&board().await).await;

    app.put(format!("/api/tickets/{}/status", ticket.id))
        .json(json!({ "status": "archived" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn editing_a_ticket_logs_only_what_changed(app: Application) {
    let ticket = ticket(&board().await).await;

    app.patch(format!("/api/tickets/{}", ticket.id))
        .json(json!({ "tag": "Spec", "description": "Sketch the first-run experience." }))
        .await
        .assert_ok()
        .assert_json(json!({ "title": "Design the onboarding flow", "tag": "Spec" }));

    app.get(format!("/api/tickets/{}/events", ticket.id))
        .await
        .assert_json_count(2)
        .assert_json_fragment(json!({ "action": "tagged", "change": "Design → Spec" }))
        .assert_json_fragment(json!({ "action": "description_edited", "change": null }));
}

#[laravel::test]
async fn adding_a_comment_also_writes_an_audit_entry(app: Application) {
    let ticket = ticket(&board().await).await;

    app.post(format!("/api/tickets/{}/comments", ticket.id))
        .json(json!({ "body": "I can pick this up after the sprint." }))
        .await
        .assert_created();

    app.get(format!("/api/tickets/{}", ticket.id))
        .await
        .assert_ok()
        .assert_json(json!({
            "comments": [{ "body": "I can pick this up after the sprint." }],
            "events": [{ "actor": "OC", "action": "commented" }],
        }));
}

#[laravel::test]
async fn an_empty_comment_is_rejected(app: Application) {
    let ticket = ticket(&board().await).await;

    app.post(format!("/api/tickets/{}/comments", ticket.id))
        .json(json!({ "body": "  " }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["body"]);
}

#[laravel::test]
async fn a_missing_ticket_is_not_found(app: Application) {
    app.get("/api/tickets/999999").await.assert_not_found();
}

#[laravel::test]
async fn deleting_a_ticket_removes_its_comments_and_history(app: Application) {
    let ticket = ticket(&board().await).await;
    app.post(format!("/api/tickets/{}/comments", ticket.id))
        .json(json!({ "body": "Soon gone." }))
        .await
        .assert_created();

    app.delete(format!("/api/tickets/{}", ticket.id))
        .await
        .assert_no_content();

    app.get(format!("/api/tickets/{}", ticket.id)).await.assert_not_found();
    app.assert_database_missing("comments", json!({ "ticket_id": ticket.id }))
        .await;
    app.assert_database_missing("ticket_events", json!({ "ticket_id": ticket.id }))
        .await;
}

#[laravel::test]
async fn the_ai_assistant_can_take_a_ticket_and_work_on_it(app: Application) {
    let ticket = ticket(&board().await).await;

    app.patch(format!("/api/tickets/{}", ticket.id))
        .json(json!({ "assignee": "AI", "actor": "AI" }))
        .await
        .assert_ok()
        .assert_json(json!({ "assignee": "AI" }));
    app.put(format!("/api/tickets/{}/status", ticket.id))
        .json(json!({ "status": "progress", "actor": "AI" }))
        .await
        .assert_ok();
    app.post(format!("/api/tickets/{}/comments", ticket.id))
        .json(json!({ "body": "Starting on this now.", "author": "AI" }))
        .await
        .assert_created()
        .assert_json(json!({ "author": "AI" }));

    app.get(format!("/api/tickets/{}/events", ticket.id))
        .await
        .assert_json(json!([
            { "actor": "AI", "action": "commented" },
            { "actor": "AI", "action": "moved", "change": "To Do → In Progress" },
            { "actor": "AI", "action": "assigned", "change": "OC → AI" },
        ]));
}

#[laravel::test]
async fn people_default_to_oc(app: Application) {
    let ticket = ticket(&board().await).await;

    app.post(format!("/api/tickets/{}/comments", ticket.id))
        .json(json!({ "body": "Mine." }))
        .await
        .assert_json(json!({ "author": "OC" }));
    app.get(format!("/api/tickets/{}", ticket.id))
        .await
        .assert_json(json!({ "assignee": "OC", "events": [{ "actor": "OC" }] }));
}

#[laravel::test]
async fn a_board_description_can_be_set_and_cleared(app: Application) {
    let board = board().await;

    app.get(format!("/api/boards/{}", board.id))
        .await
        .assert_json(json!({ "description": null }));

    app.patch(format!("/api/boards/{}", board.id))
        .json(json!({ "description": "Everything the team is working on." }))
        .await
        .assert_ok()
        .assert_json(json!({ "title": "Product Roadmap", "description": "Everything the team is working on." }));

    app.patch(format!("/api/boards/{}", board.id))
        .json(json!({ "title": "Roadmap" }))
        .await
        .assert_json(json!({ "title": "Roadmap", "description": "Everything the team is working on." }));

    app.patch(format!("/api/boards/{}", board.id))
        .json(json!({ "description": null }))
        .await
        .assert_json(json!({ "description": null }));
}

#[laravel::test]
async fn a_board_description_has_a_length_limit(app: Application) {
    let board = board().await;

    app.patch(format!("/api/boards/{}", board.id))
        .json(json!({ "description": "x".repeat(501) }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["description"]);
}

#[laravel::test]
async fn the_boards_list_counts_what_is_to_do_and_in_progress(app: Application) {
    let roadmap = board().await;
    let empty = board().await;
    ticket(&roadmap).await;
    ticket(&roadmap).await;
    let started = ticket(&roadmap).await;
    app.put(format!("/api/tickets/{}/status", started.id))
        .json(json!({ "status": "progress" }))
        .await
        .assert_ok();

    app.get("/api/boards")
        .await
        .assert_ok()
        .assert_json(json!([
            { "id": roadmap.id, "title": "Product Roadmap", "todo_count": 2, "progress_count": 1 },
            { "id": empty.id, "todo_count": 0, "progress_count": 0 },
        ]));
}
