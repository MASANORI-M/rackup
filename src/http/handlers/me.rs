use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Sometimes;

use crate::models::User;

/// `GET /me`: 自分のプロフィールの編集画面。パスワードのハッシュなどは渡さない。
pub async fn edit(user: Authenticated<User>) -> Page {
    inertia::render(
        "Me/Edit",
        props! {
            "name" => &user.name,
            "displayName" => &user.display_name,
            "note" => &user.note,
        },
    )
}

/// プロフィール更新フォームの入力。ログイン済みなら送れる（`authenticated`）。
///
/// 送られなかった項目（`Sometimes::Missing`）は、今の値のまま残す。
/// 明示的に空（`null`）で送られた `Option` の項目は、空にする。
#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[validate(max_length(255))]
    pub display_name: Sometimes<Option<String>>,
    #[validate(max_length(1000))]
    pub note: Sometimes<Option<String>>,
}

/// `PATCH /me`: 自分の名前、表示名、メモを更新する。更新できるのは本人の行だけ（ログイン中のユーザー）。
pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    update!(user { ..input }).await?;

    Ok(Redirect::back())
}
