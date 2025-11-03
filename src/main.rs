use actix_web::{App, HttpResponse, HttpServer, Responder, get, post, web};
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Serialize)]
struct User {
    id: u32,
    name: String,
}

#[derive(Deserialize)]
struct NewUser {
    name: String,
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

#[get("/")]
async fn root() -> impl Responder {
    HttpResponse::Ok().body("Hello, Actix REST API!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // load file .env
    dotenv().ok();

    let host = env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = env::var("APP_POST").unwrap_or_else(|_| "8080".to_string());
    let app_name = env::var("APP_NAME").unwrap_or_else(|_| "REST svr".to_string());

    println!("🚀 Server {app_name} at http://{host}:{port}");

    HttpServer::new(|| {
        App::new()
            .service(root)
            .service(list_user)
            .service(create_user)
            .route("/users/{id}", web::get().to(get_user))
    })
    .bind((host.as_str(), port.parse::<u16>().unwrap()))?
    .run()
    .await
}
