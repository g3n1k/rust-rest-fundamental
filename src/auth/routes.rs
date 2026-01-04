use crate::auth::{model::*, service};
use crate::{config::Config, db::DbPool};
use actix_web::{HttpResponse, Responder, post, web};

#[post("/login")]
async fn login(
    pool: web::Data<DbPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>,
) -> impl Responder {
    match service::login(&pool, &config, body.into_inner()).await {
        Some(token) => HttpResponse::Ok().json(LoginResponse {
            access_token: token,
            token_type: "Bearer".into(),
        }),
        None => HttpResponse::Unauthorized().finish(),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(login);
}
