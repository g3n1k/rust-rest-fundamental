use crate::db::DbPool;
use crate::products::{model::*, repository};

pub async fn list(pool: &DbPool) -> Vec<Product> {
    repository::get_all(pool).await
}

pub async fn one(pool: &DbPool, id: i64) -> Option<Product> {
    repository::get_one(pool, id).await
}

pub async fn add(pool: &DbPool, data: CreateProduct) -> Option<Product> {
    repository::create(pool, data).await
}

pub async fn update(pool: &DbPool, id: i64, data: UpdateProduct) -> Option<Product> {
    repository::update(pool, id, data).await
}

pub async fn delete(pool: &DbPool, id: i64) -> bool {
    repository::delete(pool, id).await
}
