use laravel::db::seeder;
use laravel::model::create;

use crate::config::services::AdminSeed;
use crate::models::User;

/// 初期パスワードの最小の文字数。
const MIN_PASSWORD_CHARS: usize = 8;

/// 最初の Admin を作る seeder。何度実行しても Admin は増えない（冪等）。
///
/// - 有効な Admin がすでにいれば、何もしない。
/// - 初期パスワードが未設定、または 8 文字未満なら、エラーにする。
/// - Admin は `must_change_password` が真で作る（初回ログインで変更させる）。
/// - 6 桁のログインIDを発行し、標準出力に一度だけ表示する。
#[seeder]
pub async fn admin() -> laravel::Result<()> {
    if User::query()
        .filter(User::is_admin.eq(true) & User::active())
        .exists()
        .await?
    {
        return Ok(());
    }

    let config = laravel::config();
    let seed = config.section::<AdminSeed>();

    let Some(password) = seed
        .password
        .as_deref()
        .filter(|password| password.chars().count() >= MIN_PASSWORD_CHARS)
    else {
        return Err(laravel::Error::msg(
            "ADMIN_INITIAL_PASSWORD は8文字以上で設定してください（.env に書く）",
        ));
    };

    let login_id = User::issue_login_id().await?;

    create!(User {
        login_id: &login_id,
        name: &seed.name,
        password_hash: password,
        must_change_password: true,
        is_admin: true,
    })
    .await?;

    println!("Admin を作成しました。ログインID: {login_id}（この表示は一度だけです。控えてください）");

    Ok(())
}
