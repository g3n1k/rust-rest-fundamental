mod app;
mod auth;
mod config;
mod db;
mod products;
mod users;
mod middleware;

use app::run_app;
use config::Config;
use db::connect_db;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = Config::from_env();
    let pool = connect_db(&config.database_url).await;

    run_app(config, pool).await
}
