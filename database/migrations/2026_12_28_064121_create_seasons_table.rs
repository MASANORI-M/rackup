use laravel::db::Transaction;

/// `seasons`（シーズン）を作る。期は spring / summer / autumn。開始日が終了日より後になる行は、DB でも拒否する。
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("seasons", |table| {
            table.id();
            table.uuid("uuid").unique();
            table.small_integer("year");
            table.enumeration("term", ["spring", "summer", "autumn"]);
            table.string("name");
            table.date("starts_on");
            table.date("ends_on");
            table.timestamps_tz();
            table.soft_deletes_tz();
        })
        .await?;

    tx.query("ALTER TABLE seasons ADD CONSTRAINT seasons_period_check CHECK (starts_on <= ends_on)")
        .statement()
        .await?;

    Ok(())
}
