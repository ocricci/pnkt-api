use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_events", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().cascade_on_delete();
            table.enumeration("actor", ["OC", "AI"]);
            table.string("action").length(50);
            table.string("change").nullable();
            table.timestamps();

            table.index(["ticket_id", "created_at"]);
        })
        .await
}
