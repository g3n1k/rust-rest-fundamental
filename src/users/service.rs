use crate::db::DbPool;
use crate::users::{model::*, repository};

pub async fn list(pool: &DbPool) -> Vec<User> {
    repository::get_all(pool).await
}

pub async fn add(pool: &DbPool, data: CreateUser) -> Option<User> {
    repository::create(pool, data).await
}
