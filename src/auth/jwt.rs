use chrono::{ Duration, Utc };
use jsonwebtoken::{ EncodingKey, Header, encode };
use serde::{ Deserialize, Serialize };

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub exp: usize,
}

pub fn generate_jwt(user_id: i64, secret: &str, exp_minutes: i64) -> String {
    let expiration = Utc::now()
        .checked_add_signed(Duration::minutes(exp_minutes))
        .expect("valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: user_id,
        exp: expiration,
    };

    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes())).expect(
        "JWT encode failed"
    )
}
// src/middleware/jwt_auth.rs
