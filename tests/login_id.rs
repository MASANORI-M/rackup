use std::collections::HashSet;

use app::domain::login_id;
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn issued_ids_are_six_digits_and_never_repeat(_app: Application) -> laravel::Result<()> {
    let mut seen = HashSet::new();

    for _ in 0..30 {
        let id = User::issue_login_id().await?;

        assert!(login_id::is_valid(&id), "{id} は6桁の数字ではない");
        assert!(seen.insert(id.clone()), "{id} が重複した");

        create!(User::factory() { login_id: &id }).await?;
    }

    Ok(())
}

#[laravel::test]
async fn an_issued_id_differs_from_existing_and_deleted_users(_app: Application) -> laravel::Result<()> {
    let alive = User::factory().create().await?;
    let gone = create!(User::factory() { deleted_at: laravel::now() }).await?;

    for _ in 0..20 {
        let id = User::issue_login_id().await?;

        assert_ne!(id, alive.login_id);
        assert_ne!(id, gone.login_id);
    }

    Ok(())
}

#[laravel::test]
async fn active_excludes_deleted_users(_app: Application) -> laravel::Result<()> {
    let alive = User::factory().create().await?;
    create!(User::factory() { deleted_at: laravel::now() }).await?;

    let users = User::query().filter(User::active()).get().await?;

    assert_eq!(users.len(), 1);
    assert_eq!(users[0].id, alive.id);

    Ok(())
}
