use crate::db::DbPool;
use sqlx::Executor;

pub async fn init_all_tables(pool: &DbPool) {
    create_users_table(pool).await;
    create_products_table(pool).await;
    println!("📦 Semua tabel database siap digunakan!");
}

async fn create_users_table(pool: &DbPool) {
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL
        )
        "#,
    )
    .await
    .expect("❌ Gagal membuat tabel users");
}

async fn create_products_table(pool: &DbPool) {
    pool.execute(
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            price REAL NOT NULL
        )
        "#,
    )
    .await
    .expect("❌ Gagal membuat tabel products");
}
