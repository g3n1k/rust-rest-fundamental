use crate::db::DbPool;
use crate::users::model::User;
use sqlx::query_as;

pub async fn find_by_email(pool: &DbPool, email: &str) -> Option<User> {
    query_as::<_, User>("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(pool)
        .await
        .ok()?
}
