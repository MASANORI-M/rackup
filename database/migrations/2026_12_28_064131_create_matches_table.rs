use laravel::db::Transaction;

/// `matches`（試合日）を作る。所属チームは `team_uuid`（`teams.uuid` を参照）。状態は scheduled / cancelled。
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matches", |table| {
            table.id();
            table.uuid("uuid").unique();
            table
                .foreign_uuid("team_uuid")
                .references("teams")
                .column("uuid")
                .restrict_on_delete();
            table.date("match_date");
            table.time("starts_at");
            table
                .enumeration("status", ["scheduled", "cancelled"])
                .default("scheduled");
            table.timestamps_tz();
            table.soft_deletes_tz();
        })
        .await?;

    // 論理削除した試合日と同じ日付を、あとから作り直せるようにする。team_uuid が先頭なので、チームごとの検索にも使える。
    tx.query(
        "CREATE UNIQUE INDEX matches_team_uuid_match_date_unique ON matches (team_uuid, match_date) WHERE deleted_at IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
