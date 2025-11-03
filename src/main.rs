use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, web};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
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

#[derive(Serialize)]
struct User {
    id: u32,
    name: String,
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
}

#[get("/")]
async fn root(config: web::Data<Config>) -> impl Responder {
    HttpResponse::Ok().body(format!("Hello, from {}!", config.app_name))
}

// GET /users
#[get("/users")]
async fn list_user() -> impl Responder {
    let users = vec![
        // .route("/", web::get().to(root))
        User {
            id: 1,
            name: "Alice".into(),
        },
        User {
            id: 2,
            name: "Bob".into(),
        },
    ];
    HttpResponse::Ok().json(users)
}

// GET /users/{id}
async fn get_user(path: web::Path<u32>) -> impl Responder {
    let id = path.into_inner();
    let user = User {
        id,
        name: format!("User {}", id),
    };
    HttpResponse::Ok().json(user)
}

// POST /users
#[post("/users")]
async fn create_user(user: web::Json<NewUser>) -> impl Responder {
    let created = User {
        id: 3,
        name: user.name.clone(),
    };
    HttpResponse::Created().json(created)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();

    println!(
        "🚀 Server {} at http://{}:{}",
        config.app_name, config.host, config.port
    );

    println!("📦 Connected to database: {}", config.database_url);

    // masukkan Config ke dalam state global Actix (Data)
    let config_data = web::Data::new(config.clone());

    HttpServer::new(move || {
        App::new()
            .app_data(config_data.clone())
            .service(root)
            .service(list_user)
            .service(create_user)
            .route("/users/{id}", web::get().to(get_user))
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await
}
