# pnkt-api

The backend of **pnkt**, a small kanban board: boards, tickets, comments and an audit log of
everything that happens to a ticket. Built with [Laravel for Rust](https://laravel.com/rust/docs)
and SQLite. The web app lives in [pnkt-web](https://github.com/ocricci/pnkt-web).

## Run it

With Docker, from a `pnkt-web` checkout next to this one:

```sh
docker compose up --build   # then open http://localhost:8080
```

Locally (Rust 1.99+, Node LTS and the `laravel` CLI):

```sh
cp .env.example .env
laravel key:generate
laravel migrate
laravel dev                 # API on http://127.0.0.1:8000
```

## API

All routes are under `/api` and speak JSON.

| Method | Route | What it does |
|---|---|---|
| `GET` `POST` | `/boards` | List boards, each with its `todo_count` and `progress_count`; create one (`title`, optional `description`) |
| `GET` | `/boards/{id}` | A board with its To Do / In Progress / Done columns |
| `PATCH` | `/boards/{id}` | Change the title and/or description |
| `POST` | `/boards/{id}/tickets` | Create a ticket (`title`, `tag`, optional `description`, `ai`) |
| `GET` `PATCH` `DELETE` | `/tickets/{id}` | A ticket with its comments and audit log; edit; delete |
| `PUT` | `/tickets/{id}/status` | Move a ticket (`status`: `todo` / `progress` / `done`) |
| `GET` `POST` | `/tickets/{id}/comments` | List and add comments |
| `GET` | `/tickets/{id}/events` | The audit log, newest first |

People are `OC` or `AI`: pass `actor`, `author` or `assignee` to act as the AI assistant;
everything defaults to `OC`. There is no authentication yet.

## Tests

```sh
cargo test
```
