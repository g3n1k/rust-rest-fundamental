use crate::db::DbPool;
use crate::products::{model::*, service};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list)
        .service(one)
        .service(create)
        .service(update)
        .service(delete);
}

#[get("")]
async fn list(db: web::Data<DbPool>) -> impl Responder {
    let product = service::list(&db).await;
    HttpResponse::Ok().json(product)
}

#[get("/{id}")]
async fn one(db: web::Data<DbPool>, path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();
    let product = service::one(&db, id).await;
    HttpResponse::Ok().json(product)
}

#[post("")]
async fn create(db: web::Data<DbPool>, data: web::Json<CreateProduct>) -> impl Responder {
    match service::add(&db, data.into_inner()).await {
        Some(product) => HttpResponse::Created().json(product),
        None => HttpResponse::InternalServerError().finish(),
    }
}

#[put("/{id}")]
async fn update(
    db: web::Data<DbPool>,
    path: web::Path<i64>,
    data: web::Json<UpdateProduct>,
) -> impl Responder {
    let id = path.into_inner();

    match service::update(&db, id, data.into_inner()).await {
        Some(product) => HttpResponse::Ok().json(product),
        None => HttpResponse::NotFound().body("Product not found"),
    }
}

#[delete("/{id}")]
async fn delete(db: web::Data<DbPool>, path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();

    if service::delete(&db, id).await {
        HttpResponse::Ok().body("Product deleted")
    } else {
        HttpResponse::NotFound().body("Product not found")
    }
}
