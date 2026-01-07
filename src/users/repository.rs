use crate::db::DbPool;
use crate::users::model::{CreateUser, User};
use sqlx::query_as;

pub async fn get_all(pool: &DbPool) -> Vec<User> {
    println!("🔍 Menjalankan query SELECT semua user...");
    let result = query_as::<_, User>("SELECT * FROM users")
        .fetch_all(pool)
        .await;

    match result {
        Ok(users) => {
            println!("✅ Ditemukan {} user", users.len());
            users
        }
        Err(e) => {
            eprintln!("❌ Gagal SELECT user: {}", e);
            vec![]
        }
    }
}

pub async fn create(pool: &DbPool, data: CreateUser) -> Option<User> {
    let result = sqlx::query("INSERT INTO users (name) VALUES (?)")
        .bind(data.name)
        .execute(pool)
        .await
        .ok()?;

    let id = result.last_insert_rowid();

    sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
}
