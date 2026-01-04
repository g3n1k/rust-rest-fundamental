use crate::auth::{jwt, model::LoginRequest};
// use crate::users::model::User;
use crate::{config::Config, db::DbPool};
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub async fn login(pool: &DbPool, config: &Config, data: LoginRequest) -> Option<String> {
    let user = crate::auth::repository::find_by_email(pool, &data.email).await?;

    let parsed_hash = PasswordHash::new(&user.password_hash).ok()?;

    Argon2::default()
        .verify_password(data.password.as_bytes(), &parsed_hash)
        .ok()?;

    Some(jwt::generate_jwt(
        user.id,
        &config.jwt_secret,
        config.jwt_exp_minutes,
    ))
}
