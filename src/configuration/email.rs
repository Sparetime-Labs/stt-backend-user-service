use crate::configuration::require_env;

pub struct EmailConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

impl EmailConfig {
    pub fn from_env() -> Result<Self, String> {
        let port = require_env("SMTP_PORT")?
            .parse::<u16>()
            .map_err(|_| "SMTP_PORT must be a valid port number".to_string())?;

        Ok(Self {
            host: require_env("SMTP_HOST")?,
            port,
            username: require_env("SMTP_USERNAME")?,
            password: require_env("SMTP_PASSWORD")?,
        })
    }
}