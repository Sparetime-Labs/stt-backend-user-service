pub mod email;
pub mod jwt;
pub mod mongo;
pub mod oauth;

pub use email::EmailConfig;
pub use jwt::JwtConfig;
pub use mongo::MongoConfig;
pub use oauth::{OAuth2Config, OAuth2ProviderConfig};

pub struct AppConfig {
    pub jwt: JwtConfig,
    pub mongo: MongoConfig,
    pub email: EmailConfig,
    pub oauth: OAuth2Config,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            jwt: JwtConfig::from_env()?,
            mongo: MongoConfig::from_env()?,
            email: EmailConfig::from_env()?,
            oauth: OAuth2Config::from_env()?,
        })
    }
}

pub(crate) fn require_env(key: &str) -> Result<String, String> {
    std::env::var(key).map_err(|_| format!("missing required env var: {key}"))
}