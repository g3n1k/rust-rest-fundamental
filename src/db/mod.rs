use sqlx::{Pool, Sqlite, sqlite::SqlitePoolOptions};

pub mod init;

pub type DbPool = Pool<Sqlite>;

pub async fn connect_db(database_url: &str) -> DbPool {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("❌ Gagal koneksi ke database");

    println!("✅ Koneksi ke database berhasil");

    init::init_all_tables(&pool).await;

    println!("📦 Semua tabel berhasil diinisialisasi");

    pool
}
