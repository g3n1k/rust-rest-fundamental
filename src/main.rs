use actix_web::{App, HttpResponse, HttpServer, Responder, delete, get, post, put, web};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite, sqlite::SqlitePoolOptions};
use std::env;

//menampung semua variable dari .env
#[derive(Debug, Clone)]
struct Config {
    app_name: String,
    host: String,
    port: u16,
    database_url: String,
}

impl Config {
    fn from_env() -> Self {
        dotenv().ok(); // load .env

        Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "MyApp".to_string()),
            host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse::<u16>()
                .expect("APP_PORT harus angka"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://data.db".to_string()),
        }
    }
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
struct User {
    id: i64,
    name: String,
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[derive(Deserialize)]
struct UpdateUser {
    name: Option<String>, // optional agar bisa di update sebagian
}

#[get("/")]
async fn root(config: web::Data<Config>) -> impl Responder {
    HttpResponse::Ok().body(format!("Hello, from {}!", config.app_name))
}

// GET /users
#[get("/users")]
async fn list_user(db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let users = sqlx::query_as::<_, User>("SELECT id, name FROM users")
        .fetch_all(db.get_ref())
        .await
        .unwrap_or_default();

    HttpResponse::Ok().json(users)
}

// GET /users/{id}
async fn get_user(path: web::Path<i64>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let id = path.into_inner();
    let user = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(db.get_ref())
        .await
        .unwrap();

    match user {
        Some(u) => HttpResponse::Ok().json(u),
        None => HttpResponse::NotFound().body("User not found"),
    }
}

// POST /users
#[post("/users")]
async fn create_user(user: web::Json<NewUser>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let result = sqlx::query("INSERT INTO users (name) VALUES (?)")
        .bind(&user.name)
        .execute(db.get_ref())
        .await
        .unwrap();

    let created = User {
        id: result.last_insert_rowid(),
        name: user.name.clone(),
    };

    HttpResponse::Created().json(created)
}

// DELETE /users/{id}
#[delete("/users/{id}")]
async fn delete_user(path: web::Path<i64>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let id = path.into_inner();

    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(db.get_ref())
        .await
        .unwrap();

    if result.rows_affected() == 0 {
        HttpResponse::NotFound().body("User not found")
    } else {
        HttpResponse::Ok().body("User deleted")
    }
}

#[put("/users/{id}")]
async fn update_user(
    path: web::Path<i64>,
    user: web::Json<UpdateUser>,
    db: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let id = path.into_inner();

    // ambil data lama untuk memastikan ada data
    let existing = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(db.get_ref())
        .await
        .unwrap();

    if existing.is_none() {
        return HttpResponse::NotFound().body("User not found");
    }

    // update field yang dikirim
    if let Some(name) = &user.name {
        sqlx::query("UPDATE users SET name =  ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(db.get_ref())
            .await
            .unwrap();
    }

    let updated = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(db.get_ref())
        .await
        .unwrap();

    HttpResponse::Ok().json(updated)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();

    println!(
        "🚀 Server {} at http://{}:{}",
        config.app_name, config.host, config.port
    );

    println!("📦 Connecting to database: {}", config.database_url);

    // ✅ Buat koneksi ke database
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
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

    // masukkan Config ke dalam state global Actix (Data)
    let config_data = web::Data::new(config.clone());
    let pool_data = web::Data::new(pool);

    HttpServer::new(move || {
        App::new()
            .app_data(config_data.clone())
            .app_data(pool_data.clone())
            .service(root)
            .service(list_user)
            .service(create_user)
            .service(delete_user)
            .service(update_user)
            .route("/users/{id}", web::get().to(get_user))
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await
}
