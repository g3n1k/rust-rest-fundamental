use crate::db::DbPool;
use crate::products::model::{CreateProduct, Product, UpdateProduct};
use sqlx::{query, query_as};

pub async fn get_all(pool: &DbPool) -> Vec<Product> {
    query_as::<_, Product>("SELECT * FROM products")
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn create(pool: &DbPool, data: CreateProduct) -> Option<Product> {
    sqlx::query_as::<_, Product>(
        "INSERT INTO products (name, price) VALUES (?, ?) RETURNING id, name, price",
    )
    .bind(data.name)
    .bind(data.price)
    .fetch_one(pool)
    .await
    .ok()
}

pub async fn get_one(pool: &DbPool, id: i64) -> Option<Product> {
    let get_one = query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .ok()?;

    Some(get_one)
}

// example how partial update algoritma
pub async fn update(pool: &DbPool, id: i64, data: UpdateProduct) -> Option<Product> {
    // get old product
    let old = query_as::<_, Product>("SELECT * FROM products WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()??;

    let new_name = data.name.unwrap_or(old.name);
    let new_price = data.price.unwrap_or(old.price);

    let updated = query_as::<_, Product>(
        "UPDATE products SET name = ?, price = ? WHERE id = ? RETURNING id, name, price",
    )
    .bind(new_name)
    .bind(new_price)
    .bind(id)
    .fetch_one(pool)
    .await
    .ok()?;

    Some(updated)
}

pub async fn delete(pool: &DbPool, id: i64) -> bool {
    let result = query("DELETE FROM products WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await;

    match result {
        Ok(res) => res.rows_affected() > 0,
        Err(_) => false,
    }
}
