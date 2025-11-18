use crate::db::DbPool;
use crate::users::{model::*, service};
use actix_web::{HttpResponse, Responder, get, post, web};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(list).service(create);
}

#[get("")]
async fn list(db: web::Data<DbPool>) -> impl Responder {
    let users = service::list(&db).await;
    HttpResponse::Ok().json(users)
}

#[post("")]
async fn create(db: web::Data<DbPool>, data: web::Json<CreateUser>) -> impl Responder {
    match service::add(&db, data.into_inner()).await {
        Some(user) => HttpResponse::Created().json(user),
        None => HttpResponse::InternalServerError().finish(),
    }
}
