use crate::auth::{ model::*, service };
use crate::{ config::Config, db::DbPool };
use actix_web::{ HttpResponse, Responder, post, web };

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(login).service(register);
}

#[post("/login")]
async fn login(
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>
) -> impl Responder {
    match service::login(&pool, &config, body.into_inner()).await {
        Some(token) =>
            HttpResponse::Ok().json(LoginResponse {
                access_token: token,
                token_type: "Bearer".into(),
            }),
        None => HttpResponse::Unauthorized().finish(),
    }
}

#[post("/register")]
async fn register(pool: web::Data<DbPool>, body: web::Json<RegisterRequest>) -> impl Responder {
    match service::register(&pool, &body.into_inner()).await {
        Some(user) => HttpResponse::Created().json(user),
        None => HttpResponse::BadRequest().body("Register Failed"),
    }
}
