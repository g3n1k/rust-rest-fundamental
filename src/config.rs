use dotenvy::dotenv;
use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub app_name: String,
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_exp_minutes: i64,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok(); // load .env

        Self {
            app_name: env::var("APP_NAME").unwrap_or_else(|_| "MyApp".to_string()),
            host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse::<u16>()
                .expect("APP_PORT harus angka"),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://data.db".to_string()),
            jwt_exp_minutes: env::var("JWT_EXPIRE_MINUTES")
                .unwrap_or_else(|_| "10".to_string())
                .parse::<i64>()
                .expect("JWT_EXPIRE_MINUTES harus angka"),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "mysuper-secret".to_string()),
        }
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
