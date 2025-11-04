mod config;
mod db;
mod models;
mod routes;

use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use config::Config;
use db::init_db;
use routes::user::*;

#[get("/")]
async fn root(config: web::Data<Config>) -> impl Responder {
    HttpResponse::Ok().body(format!("Hello, from {}!", config.app_name))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();
    let pool = init_db(&config.database_url).await;

    println!(
        "🚀 Server {} at http://{}:{}",
        config.app_name, config.host, config.port
    );

    println!("📦 Connecting to database: {}", config.database_url);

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
            .service(get_user)
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await
}
