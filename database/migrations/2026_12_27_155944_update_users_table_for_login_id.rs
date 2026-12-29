use laravel::db::Transaction;

// 本番・共有環境にまだ適用しておらず、行もないため、スターターの `users` を一度で作り替える。
// 列の削除と改名を含むので、公開後に同じ変更をするときは、段階に分けた別々のデプロイにする。
/// スターターの `users` を、6 桁のログインID、uuid、論理削除などを持つ形に作り替える。
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.drop_column(["email", "email_verified_at"]);
            table.rename_column("password", "password_hash");

            table.uuid("uuid").unique();
            table.char("login_id").length(6).unique();
            table.string("display_name").nullable();
            table.boolean("must_change_password").default(true);
            table.boolean("is_admin").default(false);
            table.text("note").nullable();

            table.timestamp_tz("created_at").nullable().change();
            table.timestamp_tz("updated_at").nullable().change();
            table.soft_deletes_tz();
        })
        .await
}
