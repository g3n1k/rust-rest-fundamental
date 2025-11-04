use crate::models::{NewUser, UpdateUser, User};
use actix_web::{HttpResponse, Responder, delete, get, post, put, web};
use sqlx::{Pool, Sqlite};

// GET /users
#[get("/users")]
async fn list_user(db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let users = sqlx::query_as::<_, User>("SELECT id, name FROM users")
        .fetch_all(db.get_ref())
        .await
        .unwrap_or_default();

    HttpResponse::Ok().json(users)
}

// GET /users/{id}
#[get("/users/{id}")]
async fn get_user(path: web::Path<i64>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let id = path.into_inner();
    let user = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(db.get_ref())
        .await
        .unwrap();

    match user {
        Some(u) => HttpResponse::Ok().json(u),
        None => HttpResponse::NotFound().body("User not found"),
    }
}

// POST /users
#[post("/users")]
async fn create_user(user: web::Json<NewUser>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let result = sqlx::query("INSERT INTO users (name) VALUES (?)")
        .bind(&user.name)
        .execute(db.get_ref())
        .await
        .unwrap();

    let created = User {
        id: result.last_insert_rowid(),
        name: user.name.clone(),
    };

    HttpResponse::Created().json(created)
}

// DELETE /users/{id}
#[delete("/users/{id}")]
async fn delete_user(path: web::Path<i64>, db: web::Data<Pool<Sqlite>>) -> impl Responder {
    let id = path.into_inner();

    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(db.get_ref())
        .await
        .unwrap();

    if result.rows_affected() == 0 {
        HttpResponse::NotFound().body("User not found")
    } else {
        HttpResponse::Ok().body("User deleted")
    }
}

#[put("/users/{id}")]
async fn update_user(
    path: web::Path<i64>,
    user: web::Json<UpdateUser>,
    db: web::Data<Pool<Sqlite>>,
) -> impl Responder {
    let id = path.into_inner();

    // ambil data lama untuk memastikan ada data
    let existing = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(db.get_ref())
        .await
        .unwrap();

    if existing.is_none() {
        return HttpResponse::NotFound().body("User not found");
    }

    // update field yang dikirim
    if let Some(name) = &user.name {
        sqlx::query("UPDATE users SET name =  ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(db.get_ref())
            .await
            .unwrap();
    }

    let updated = sqlx::query_as::<_, User>("SELECT id, name FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(db.get_ref())
        .await
        .unwrap();

    HttpResponse::Ok().json(updated)
}
