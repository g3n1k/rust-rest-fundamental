use sqlx::{Pool, Sqlite, sqlite::SqlitePoolOptions};

pub async fn init_db(database_url: &str) -> Pool<Sqlite> {
    // ✅ Buat koneksi ke database
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Gagal connect to database");

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL
        );
        "#,
    )
    .execute(&pool)
    .await
    .expect("Gagal membuat table");

    pool
}
