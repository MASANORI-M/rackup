use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::models::User;

/// ログインの試行回数の上限。ログインIDごと、接続元のネットワークごとに、15分で5回まで。
///
/// 5回続けて試せ、以降は3分に1回ずつ回復する（トークンバケット）。
fn login_limit() -> Limit {
    Limit::per(5, 15.minutes())
}

/// `GET /login`: ログイン画面を表示する。
#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

/// ログインフォームの入力。未ログインでも送れる（`anyone`）。
///
/// `login_id` は 6 桁の数字。`password` は `Password` 型で、ログに出ない。
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, digits(6))]
    login_id: String,
    #[validate(required)]
    password: Password,
}

/// `POST /login`: ログインする。
///
/// 1. ログインIDと接続元の2つのキーで、試行回数を数える。上限を超えたら、待ち時間を添えて拒否する。
/// 2. IDとパスワードを確かめる。間違い、存在しないID、論理削除済みのユーザーは、同じ文言で拒否する。
/// 3. 成功したら、ログインして、2つのキーの記録を消し、元のページ（なければホーム）へ移す。
pub async fn login(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let keys = [
        format!("login:{}", form.login_id),
        format!("ip:{}", form.request().ip_network()),
    ];

    for key in &keys {
        if let Err(too_many) = rate_limit::attempt(key, login_limit()).await? {
            let seconds = too_many.retry_after().as_secs().max(1);

            invalid!(login_id => format!("ログインに失敗した回数が多すぎます。{seconds}秒後にもう一度お試しください。"));
        }
    }

    // 論理削除済みのユーザーも、パスワード違いと同じ答えにする（どのIDが存在するかを、外から分からなくするため）。
    let user = auth
        .validate(&form.login_id, &form.password)
        .await?
        .filter(|user| user.deleted_at.is_none());

    let Some(user) = user else {
        invalid!(login_id => "ログインIDまたはパスワードが違います。");
    };

    auth.login(&user).await?;

    for key in &keys {
        rate_limit::clear(key).await?;
    }

    Ok(Redirect::intended(crate::http::handlers::home::show, ()))
}

/// `POST /logout`: ログアウトして、ログイン画面へ移す。ブラウザの履歴に残った画面も消す。
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
