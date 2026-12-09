use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("drive_files", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("drive_file_id");
            table.string("name");
            table.string("mime_type").nullable();
            table.big_integer("size").default(0);
            table.text("web_view_link").nullable();
            table.string("share_token").nullable().unique();
            table.timestamp("shared_at").nullable();
            table.timestamps();
        })
        .await
}
