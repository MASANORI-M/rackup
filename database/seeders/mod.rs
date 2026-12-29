mod admin;

use laravel::db::seeder;

pub use admin::admin;

/// `laravel db:seed` の既定の seeder。今は Admin の作成だけを呼ぶ。
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    admin().await
}
