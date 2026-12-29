// 認可マトリクス（2026-12 時点。ルート × 状態 → 期待結果）
//
// | ルート              | 未ログイン         | ログイン済み（一般・Admin） | パスワード変更が必要 | 論理削除済み       |
// |---------------------|--------------------|-----------------------------|----------------------|--------------------|
// | GET /login          | 200                | 302 → /                     | 302 → /              | （ログインできない）|
// | POST /login         | 検証 / 302 → /     | 302 → /                     | -                    | 検証エラー         |
// | GET /               | 302 → /login       | 200                         | 302 → /password/change | 302 → /login     |
// | GET /me             | 302 → /login       | 200                         | 302 → /password/change | 302 → /login     |
// | PATCH /me           | 302 → /login       | 302（戻る）                 | 302 → /password/change | 302 → /login     |
// | GET /password/change| 302 → /login       | 200                         | 200                  | 302 → /login       |
// | PUT /password       | 302 → /login       | 302 → /（検証あり）         | 302 → /（検証あり）  | 302 → /login       |
// | POST /logout        | 302 → /login       | 302 → /login                | 302 → /login         | 302 → /login       |
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// Admin のユーザーを作る。
async fn admin() -> laravel::Result<User> {
    create!(User::factory() { is_admin: true }).await
}

/// 初回ログインで、パスワード変更が必要なユーザーを作る。
async fn must_change() -> laravel::Result<User> {
    create!(User::factory() { must_change_password: true }).await
}

/// 論理削除済みのユーザーを作る。
async fn deleted() -> laravel::Result<User> {
    create!(User::factory() { deleted_at: laravel::now() }).await
}

/// ログインフォームの入力（ログインIDとパスワード）を作る。
fn credentials<'a>(user: &'a User, password: &'a str) -> [(&'a str, &'a str); 2] {
    [("login_id", user.login_id.as_str()), ("password", password)]
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/login").await.assert_ok();

    for path in ["/", "/me", "/password/change"] {
        app.get(path).await.assert_redirect_to("/login");
    }

    app.post("/logout").await.assert_redirect_to("/login");
    app.patch("/me")
        .form([("name", "x")])
        .await
        .assert_redirect_to("/login");
    app.put("/password").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn signed_in_users_and_admins_can_use_their_pages(app: Application) -> laravel::Result<()> {
    for user in [User::factory().create().await?, admin().await?] {
        app.get("/").acting_as(&user).await.assert_ok();
        app.get("/me").acting_as(&user).await.assert_ok();
        app.get("/password/change").acting_as(&user).await.assert_ok();
        app.get("/login").acting_as(&user).await.assert_redirect_to("/");
    }

    Ok(())
}

#[laravel::test]
async fn a_user_who_must_change_the_password_can_only_reach_the_change_form(app: Application) -> laravel::Result<()> {
    let user = must_change().await?;

    for path in ["/", "/me"] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_redirect_to("/password/change");
    }

    app.patch("/me")
        .acting_as(&user)
        .form([("name", "x")])
        .await
        .assert_redirect_to("/password/change");
    app.get("/password/change").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_deleted_user_who_is_signed_in_is_signed_out(app: Application) -> laravel::Result<()> {
    let user = deleted().await?;

    for path in ["/", "/me", "/password/change"] {
        app.get(path).acting_as(&user).await.assert_redirect_to("/login");
    }

    Ok(())
}

#[laravel::test]
async fn logging_in_with_the_right_password_signs_the_user_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form(credentials(&user, "password"))
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_a_malformed_id_and_a_deleted_user_are_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let gone = deleted().await?;

    app.post("/login")
        .form(credentials(&user, "wrong-password"))
        .await
        .assert_invalid(&["login_id"])
        .assert_guest();

    app.post("/login")
        .form([("login_id", "12345"), ("password", "password")])
        .await
        .assert_invalid(&["login_id"])
        .assert_guest();

    app.post("/login")
        .form(credentials(&gone, "password"))
        .await
        .assert_invalid(&["login_id"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn five_failures_lock_a_login_id_until_the_limit_recovers(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form(credentials(&user, "wrong-password"))
            .await
            .assert_invalid(&["login_id"]);
    }

    // The right password is refused while the login ID is locked.
    app.post("/login")
        .form(credentials(&user, "password"))
        .await
        .assert_invalid(&["login_id"])
        .assert_guest();

    // One attempt comes back every three minutes (five in fifteen).
    app.travel(3.minutes());

    app.post("/login")
        .form(credentials(&user, "password"))
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn five_failures_from_one_network_lock_that_network_for_every_login_id(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for id in ["111111", "222222", "333333", "444444", "555555"] {
        app.post("/login")
            .form([("login_id", id), ("password", "wrong-password")])
            .with_ip([203, 0, 113, 7])
            .await
            .assert_invalid(&["login_id"]);
    }

    app.post("/login")
        .form(credentials(&user, "password"))
        .with_ip([203, 0, 113, 7])
        .await
        .assert_invalid(&["login_id"])
        .assert_guest();

    // Another network is not affected.
    app.post("/login")
        .form(credentials(&user, "password"))
        .with_ip([203, 0, 113, 8])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_successful_login_clears_the_failures(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..4 {
        app.post("/login")
            .form(credentials(&user, "wrong-password"))
            .await
            .assert_invalid(&["login_id"]);
    }

    app.post("/login")
        .form(credentials(&user, "password"))
        .await
        .assert_authenticated_as(&user);

    for _ in 0..4 {
        app.post("/login")
            .form(credentials(&user, "wrong-password"))
            .await
            .assert_invalid(&["login_id"]);
    }

    app.post("/login")
        .form(credentials(&user, "password"))
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn logging_out_signs_the_user_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn changing_the_password_clears_the_forced_change(app: Application) -> laravel::Result<()> {
    let user = must_change().await?;

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong"),
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["password"]);

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect_to("/");

    let stored = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert!(!stored.must_change_password);

    app.get("/").acting_as(&stored).await.assert_ok();

    app.post("/login")
        .form(credentials(&user, "a-new-password"))
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_edit_only_their_own_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/me")
        .acting_as(&user)
        .form([("name", "新しい名前"), ("display_name", "表示名"), ("note", "メモ")])
        .await
        .assert_redirect();

    let stored = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert_eq!(stored.name, "新しい名前");
    assert_eq!(stored.display_name.as_deref(), Some("表示名"));
    assert_eq!(stored.note.as_deref(), Some("メモ"));

    let untouched = User::query().filter(User::id.eq(other.id)).first_or_fail().await?;
    assert_eq!(untouched.name, other.name);

    app.patch("/me")
        .acting_as(&user)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn pages_render_the_expected_components_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").await.assert_inertia().component("Auth/Login");

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Home")
        .equals("name", user.name.as_str());

    app.get("/me")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Me/Edit")
        .equals("name", user.name.as_str())
        .missing("password_hash")
        .missing("remember_token");

    app.get("/password/change")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Auth/ChangePassword")
        .equals("required", false);

    let forced = must_change().await?;
    app.get("/password/change")
        .acting_as(&forced)
        .await
        .assert_inertia()
        .equals("required", true);

    Ok(())
}

#[laravel::test]
async fn a_user_who_must_change_the_password_can_still_log_out_and_submit_the_change(
    app: Application,
) -> laravel::Result<()> {
    let user = must_change().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_invalid(&["password"]);

    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "a-new-password"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn a_deleted_user_cannot_change_anything(app: Application) -> laravel::Result<()> {
    let user = deleted().await?;

    app.patch("/me")
        .acting_as(&user)
        .form([("name", "乗っ取り")])
        .await
        .assert_redirect_to("/login");
    app.put("/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "a-new-password"),
            ("password_confirmation", "a-new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    let stored = User::query().filter(User::id.eq(user.id)).first_or_fail().await?;
    assert_ne!(stored.name, "乗っ取り");

    Ok(())
}

#[laravel::test]
async fn failures_against_a_deleted_user_count_toward_the_lock(app: Application) -> laravel::Result<()> {
    let gone = deleted().await?;

    for _ in 0..5 {
        app.post("/login")
            .form(credentials(&gone, "password"))
            .await
            .assert_invalid(&["login_id"]);
    }

    // The sixth answer is the lock message, not the credentials message.
    app.post("/login")
        .form(credentials(&gone, "password"))
        .await
        .assert_invalid_messages(&[("login_id", "秒後")]);

    Ok(())
}

#[laravel::test]
async fn the_admin_flag_does_not_change_who_can_log_in(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/login")
        .form(credentials(&admin, "password"))
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&admin);

    Ok(())
}
