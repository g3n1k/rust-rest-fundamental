use crate::config::Config;
use crate::db::DbPool;
use crate::{products, users};
use actix_web::{App, HttpResponse, HttpServer, web};

pub async fn run_app(config: Config, pool: DbPool) -> std::io::Result<()> {
    let addr = config.address();

    println!("🚀 [{}] running at http://{}", config.app_name, addr);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route(
                "/",
                web::get().to(|| async { HttpResponse::Ok().body("✅ API Ready!") }),
            )
            .service(web::scope("/users").configure(users::routes::config))
            .service(web::scope("/products").configure(products::routes::config))
    })
    .bind(addr)?
    .run()
    .await
}
