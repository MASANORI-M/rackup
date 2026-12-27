use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_created_user_gets_a_version_7_uuid(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    // The version digit is the first character of the third group.
    assert_eq!(user.uuid.to_string().chars().nth(14), Some('7'));

    let stored = User::query().filter(User::uuid.eq(user.uuid)).first_or_fail().await?;
    assert_eq!(stored.id, user.id);

    Ok(())
}

#[laravel::test]
async fn factory_users_have_distinct_six_digit_login_ids(_app: Application) -> laravel::Result<()> {
    let users = User::factory().count(5).create().await?;

    let mut ids: Vec<_> = users.iter().map(|user| user.login_id.clone()).collect();
    assert!(
        ids.iter()
            .all(|id| id.len() == 6 && id.chars().all(|c| c.is_ascii_digit()))
    );

    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 5);

    Ok(())
}

#[laravel::test]
async fn a_new_user_is_not_deleted(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert!(user.deleted_at.is_none());
    assert!(!user.is_admin);

    Ok(())
}
