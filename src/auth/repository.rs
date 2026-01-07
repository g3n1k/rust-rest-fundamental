use crate::db::DbPool;
use crate::auth::model::PublicUser;
use crate::users::model::User;
use sqlx::query_as;

pub async fn find_by_email(pool: &DbPool, email: &str) -> Option<User> {
    query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(pool).await
        .ok()?
}

pub async fn create_user(
    pool: &DbPool,
    name: &str,
    email: &str,
    password_hash: &str
) -> Option<PublicUser> {
    query_as::<_, PublicUser>(
        r#"
        INSERT INTO users (name, email, password_hash)
        VALUES (?, ?, ?)
        RETURNING id, name, email
        "#
    )
        .bind(name)
        .bind(email)
        .bind(password_hash)
        .fetch_one(pool).await
        .ok()
}
