use crate::auth::{ jwt, model::*, repository };
use crate::{ config::Config, db::DbPool };
use argon2::{ Argon2, PasswordHash, PasswordVerifier };
use password_hash::{ PasswordHasher, SaltString, rand_core::OsRng };

pub async fn login(pool: &DbPool, config: &Config, data: LoginRequest) -> Option<String> {
    // find user
    let user = crate::auth::repository::find_by_email(pool, &data.email).await?;

    let parsed_hash = PasswordHash::new(&user.password_hash).ok()?;

    Argon2::default().verify_password(data.password.as_bytes(), &parsed_hash).ok()?;

    Some(jwt::generate_jwt(user.id, &config.jwt_secret, config.jwt_exp_minutes))
}

pub async fn register(pool: &DbPool, data: &RegisterRequest) -> Option<PublicUser> {
    // generate salt
    let salt = SaltString::generate(&mut OsRng);

    // hash password
    let password_hash = Argon2::default()
        .hash_password(data.password.as_bytes(), &salt)
        .ok()?
        .to_string();

    repository::create_user(pool, &data.name, &data.email, &password_hash).await
}
