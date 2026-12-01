use laravel::prelude::*;
use laravel::routing::resource;
use serde_json::json;

use crate::http::handlers::{boards, comments, ticket_events, ticket_statuses, tickets};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    resource!(boards::{index, store, show, update});

    route.post("/boards/{board}/tickets", tickets::store);
    route.get("/tickets/{ticket}", tickets::show);
    route.patch("/tickets/{ticket}", tickets::update);
    route.delete("/tickets/{ticket}", tickets::destroy);
    route.put("/tickets/{ticket}/status", ticket_statuses::update);

    route.get("/tickets/{ticket}/comments", comments::index);
    route.post("/tickets/{ticket}/comments", comments::store);
    route.get("/tickets/{ticket}/events", ticket_events::index);
}
