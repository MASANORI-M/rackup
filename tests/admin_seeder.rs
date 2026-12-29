use app::models::User;
use app::seeders::admin;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_seeder_creates_one_admin_who_must_change_the_password(_app: Application) -> laravel::Result<()> {
    admin().await?;
    admin().await?;

    let admins = User::query().filter(User::is_admin.eq(true)).get().await?;
    assert_eq!(admins.len(), 1);

    let admin = &admins[0];
    assert!(admin.must_change_password);
    assert!(admin.deleted_at.is_none());
    assert_eq!(admin.login_id.len(), 6);

    Ok(())
}

#[laravel::test]
async fn the_admin_can_log_in_with_the_initial_password(app: Application) -> laravel::Result<()> {
    admin().await?;
    let admin = User::query().filter(User::is_admin.eq(true)).first_or_fail().await?;

    app.post("/login")
        .form([
            ("login_id", admin.login_id.as_str()),
            ("password", "test-admin-password"),
        ])
        .await
        .assert_authenticated_as(&admin);

    Ok(())
}
