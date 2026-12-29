use laravel::config::Section;

/// エラー報告（Sentry）の設定。`SENTRY_DSN` が無ければ、送らない。
#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// 最初の Admin を作るための設定（`ADMIN_NAME`、`ADMIN_INITIAL_PASSWORD`）。
///
/// 初期パスワードをログに出さないよう、`Debug` は付けない。未設定でもアプリは起動する（seeder が実行時に確かめる）。
#[derive(Clone, Section)]
pub struct AdminSeed {
    #[env("ADMIN_NAME", default = "管理者")]
    pub name: String,

    #[env("ADMIN_INITIAL_PASSWORD")]
    pub password: Option<String>,
}
