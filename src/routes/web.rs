use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, home, me, password};
use crate::http::middleware::{ensure_account_is_active, require_password_change};

/// 画面のルート。
///
/// - 未ログインの人だけ: `/login`。
/// - ログイン済み（論理削除でない）: `/logout`、パスワード変更。
/// - さらに、パスワード変更が済んでいる人だけ: `/`、`/me`。
pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route
        .middleware((Authenticate, ensure_account_is_active))
        .group(|route| {
            route.post("/logout", auth::logout);
            route.get("/password/change", password::edit);
            route.put("/password", password::update);

            route.middleware(require_password_change).group(|route| {
                route.get("/", home::show);
                route.get("/me", me::edit);
                route.patch("/me", me::update);
            });
        });

    route.fallback(async || laravel::abort(404));
}
