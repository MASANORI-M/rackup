use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::models::User;

/// ログイン中に論理削除されたユーザーを、ログアウトさせて、ログイン画面へ移すミドルウェア。
///
/// セッションの認証は `deleted_at` を見ないので、リクエストのたびにここで確かめる。
#[middleware]
pub async fn ensure_account_is_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.deleted_at.is_some()
    {
        auth.logout().await?;

        return Ok(Redirect::to("/login").into_response());
    }

    Ok(next.run(request).await)
}

/// `must_change_password` が真のユーザーを、パスワード変更の画面へ移すミドルウェア。
///
/// 変更が済むまで、ほかの画面は使えない。変更画面とログアウトには付けない。
#[middleware]
pub async fn require_password_change(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.must_change_password
    {
        return Ok(Redirect::to("/password/change").into_response());
    }

    Ok(next.run(request).await)
}
