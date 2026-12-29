use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

/// `GET /password/change`: パスワード変更の画面。`required` が真なら、初回ログインの強制変更として案内を出す。
pub async fn edit(user: Authenticated<User>) -> Page {
    inertia::render(
        "Auth/ChangePassword",
        props! { "required" => user.must_change_password },
    )
}

/// パスワード変更フォームの入力。ログイン済みなら送れる（`authenticated`）。
///
/// - `current_password`: 今のパスワードと一致すること。
/// - `password`: 8 文字以上、確認欄（`password_confirmation`）と一致、今のものとは別の値。
#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed, different(current_password))]
    password: Password,
}

/// `PUT /password`: パスワードを変更し、`must_change_password` を偽に戻して、ホームへ移す。
pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    update!(user {
        must_change_password: false
    })
    .await?;

    Ok(Redirect::to("/"))
}
