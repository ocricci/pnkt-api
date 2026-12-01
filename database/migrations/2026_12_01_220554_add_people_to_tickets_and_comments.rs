use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tickets", |table| {
            table.enumeration("assignee", ["OC", "AI"]).default("OC");
        })
        .await?;

    tx.schema()
        .alter("comments", |table| {
            table.enumeration("author", ["OC", "AI"]).default("OC");
        })
        .await
}
