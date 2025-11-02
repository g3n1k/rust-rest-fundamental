use actix_web::{App, HttpResponse, HttpServer, Responder, get};

#[get("/")]
async fn root() -> impl Responder {
    HttpResponse::Ok().body("Hello, Actix REST API!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Server running at http://127.0.0.1:8080");

    HttpServer::new(|| App::new().service(root))
        .bind(("0.0.0.0", 8080))?
        .run()
        .await
}
