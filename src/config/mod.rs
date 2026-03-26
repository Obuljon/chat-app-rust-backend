pub mod json_config;

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct Settings {
    pub server: ServerSettings,
    pub database: DatabaseSettings,
    pub redis: RedisSettings,
    pub auth: AuthSettings,
    pub observability: ObservabilitySettings,
}

#[derive(Clone, Deserialize)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_allowed_origins")]
    pub allowed_origins: Vec<String>,
}

#[derive(Clone, Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

#[derive(Clone, Deserialize)]
pub struct RedisSettings {
    pub url: String,
}

#[derive(Clone, Deserialize)]
pub struct AuthSettings {
    pub jwt_secret: String,
    pub jwt_access_ttl_minutes: i64,
}

#[derive(Clone, Deserialize)]
pub struct ObservabilitySettings {
    pub log_level: String,
    pub otlp_endpoint: String,
}

impl Settings {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());

        let mut builder = config::Config::builder()
            .add_source(config::File::with_name("config/base").required(false))
            .add_source(config::File::with_name(&format!("config/{env}")).required(false))
            .set_default("server.host", "127.0.0.1")?
            .set_default("server.port", 8080)?
            .set_default(
                "database.url",
                "postgres://chat:secret@localhost:5432/chatdb",
            )?
            .set_default("database.max_connections", 20)?
            .set_default("database.min_connections", 2)?
            .set_default("redis.url", "redis://localhost:6379")?
            .set_default("auth.jwt_secret", "your-super-secret-key-min-32-chars")?
            .set_default("auth.jwt_access_ttl_minutes", 15)?
            .set_default("observability.log_level", "info")?
            .set_default("observability.otlp_endpoint", "http://localhost:4317")?;

        if let Ok(val) = std::env::var("SERVER_HOST") {
            builder = builder.set_override("server.host", val)?;
        }
        if let Ok(val) = std::env::var("SERVER_PORT") {
            builder = builder.set_override("server.port", val.parse::<u16>().unwrap_or(8080))?;
        }
        if let Ok(val) = std::env::var("DATABASE_URL") {
            builder = builder.set_override("database.url", val)?;
        }
        if let Ok(val) = std::env::var("DATABASE_MAX_CONNECTIONS") {
            builder = builder
                .set_override("database.max_connections", val.parse::<u32>().unwrap_or(20))?;
        }
        if let Ok(val) = std::env::var("DATABASE_MIN_CONNECTIONS") {
            builder = builder
                .set_override("database.min_connections", val.parse::<u32>().unwrap_or(2))?;
        }
        if let Ok(val) = std::env::var("REDIS_URL") {
            builder = builder.set_override("redis.url", val)?;
        }
        if let Ok(val) = std::env::var("JWT_SECRET") {
            builder = builder.set_override("auth.jwt_secret", val)?;
        }
        if let Ok(val) = std::env::var("JWT_ACCESS_TTL_MINUTES") {
            builder = builder.set_override(
                "auth.jwt_access_ttl_minutes",
                val.parse::<i64>().unwrap_or(15),
            )?;
        }
        if let Ok(val) = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT") {
            builder = builder.set_override("observability.otlp_endpoint", val)?;
        }

        let config = builder.build()?;
        let mut settings: Settings = config.try_deserialize()?;

        if let Ok(val) = std::env::var("CORS_ALLOWED_ORIGINS") {
            settings.server.allowed_origins = parse_allowed_origins(&val);
        }

        Ok(settings)
    }
}

fn default_allowed_origins() -> Vec<String> {
    vec![
        "http://localhost:3000".to_string(),
        "http://127.0.0.1:3000".to_string(),
        "http://localhost:5173".to_string(),
        "http://127.0.0.1:5173".to_string(),
    ]
}

fn parse_allowed_origins(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}
