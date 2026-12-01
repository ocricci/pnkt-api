use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tickets", |table| {
            table.id();
            table.foreign_id("board_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.string("tag").length(50);
            table.enumeration("status", ["todo", "progress", "done"]).default("todo");
            table.boolean("ai").default(false);
            table.timestamp("status_changed_at");
            table.timestamps();

            table.index(["board_id", "status", "status_changed_at"]);
        })
        .await
}
