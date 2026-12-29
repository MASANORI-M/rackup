use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::User;

/// `GET /`: ログイン後のホーム（仮の画面。名前を出すだけ。本来のホームは 05.md と 08.md で作る）。
#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Home", props! { "name" => &user.name })
}
