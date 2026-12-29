use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::Condition;
use laravel::hash::PasswordHash;
use laravel::model::{Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::domain::login_id;

/// ログインするユーザー（`users` テーブル）。
///
/// - 関連付けと URL には `id` ではなく `uuid` を使う。
/// - ログインには 6 桁の `login_id` を使う（メールは使わない）。
/// - 論理削除は `deleted_at` で行う。フレームワークは自動では除外しないので、取得時は `User::active()` を使う。
/// - `password_hash` と `remember_token` は、画面に渡す JSON に含めない（`serde(skip)`）。
#[model(hooks)]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub uuid: Uuid,
    #[auth(username)]
    pub login_id: String,
    pub name: String,
    pub display_name: Option<String>,
    #[serde(skip)]
    #[auth(password)]
    pub password_hash: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub must_change_password: bool,
    pub is_admin: bool,
    pub note: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl Hooks for User {
    /// 作成の直前に呼ばれる。`uuid` が未設定なら、UUIDv7（時刻順に並ぶ）を採番する。
    async fn creating(user: &mut Draft<Self>) -> laravel::Result<()> {
        if user.get(User::uuid).is_none() {
            user.set(User::uuid, laravel::str::uuid7());
        }

        Ok(())
    }
}

impl User {
    /// 論理削除されていないユーザーの条件（`deleted_at IS NULL`）。
    ///
    /// 論理削除したユーザーも表に残るので、ユーザーを探すときは、この条件を付ける。
    pub fn active() -> Condition {
        User::deleted_at.is_null()
    }

    /// まだ誰も使っていない 6 桁のログインIDを、乱数で発行する。
    ///
    /// 論理削除したユーザーのIDも「使用済み」に数える（IDを再利用しない）。
    /// 重複したら引き直し、`ISSUE_LOGIN_ID_ATTEMPTS` 回で見つからなければ 500 にする。
    pub async fn issue_login_id() -> laravel::Result<String> {
        for _ in 0..ISSUE_LOGIN_ID_ATTEMPTS {
            let Some(id) = login_id::from_random_text(&laravel::str::random(64)) else {
                continue;
            };

            if !User::query().filter(User::login_id.eq(id.as_str())).exists().await? {
                return Ok(id);
            }
        }

        laravel::abort!(500)
    }
}

/// ログインIDの発行で、重複したときに引き直す回数の上限。
const ISSUE_LOGIN_ID_ATTEMPTS: usize = 20;

/// テスト用のユーザーを作るファクトリ。パスワードは `password`、一般ユーザーで、パスワード変更は求めない。
#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    /// 既定値。ログインIDは、重複しない 6 桁（先頭を 0 で埋める）。
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            login_id: format!("{:06}", fake.unique().number(0..=999_999_u32)),
            name: fake.name(),
            password_hash: "password",
            must_change_password: false,
            is_admin: false,
        })
    }
}
