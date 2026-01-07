use serde::{ Deserialize, Serialize };

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub password_hash: String,
}

#[derive(Deserialize)]
pub struct CreateUser {
    pub name: String,
}
