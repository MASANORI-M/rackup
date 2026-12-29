use laravel::db::Transaction;

/// `teams`（チーム）を作る。所属シーズンは `season_uuid`（`seasons.uuid` を参照）。曜日は 0（日）〜 6（土）。
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.uuid("uuid").unique();
            table
                .foreign_uuid("season_uuid")
                .references("seasons")
                .column("uuid")
                .restrict_on_delete();
            table.enumeration("league", ["JPA", "JCL"]);
            table.enumeration("game", ["8ball", "9ball"]);
            table.string("name");
            // 0 = 日曜 〜 6 = 土曜
            table.small_integer("weekday");
            table.time("starts_at");
            table.text("note").nullable();
            table.timestamps_tz();
            table.soft_deletes_tz();

            table.index(["season_uuid"]);
        })
        .await?;

    tx.query("ALTER TABLE teams ADD CONSTRAINT teams_weekday_check CHECK (weekday BETWEEN 0 AND 6)")
        .statement()
        .await?;

    Ok(())
}
