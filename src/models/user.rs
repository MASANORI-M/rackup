use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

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
    async fn creating(user: &mut Draft<Self>) -> laravel::Result<()> {
        if user.get(User::uuid).is_none() {
            user.set(User::uuid, laravel::str::uuid7());
        }

        Ok(())
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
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
