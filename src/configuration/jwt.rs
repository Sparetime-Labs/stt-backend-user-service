use crate::configuration::require_env;

pub struct JwtConfig {
    pub secret: String,
    pub ttl: i64,
    pub issuer: String,
    pub username_claim: String,
    pub refresh_ttl: i64,
}

impl JwtConfig {
    pub fn from_env() -> Result<Self, String> {
        let ttl = require_env("JWT_TTL")?
            .parse::<i64>()
            .map_err(|_| "JWT_TTL must be a number".to_string())?;

        Ok(Self {
            secret: require_env("JWT_SECRET")?,
            ttl,
            issuer: require_env("JWT_ISSUER")?,
            username_claim: require_env("JWT_USERNAME_CLAIM")?,
            refresh_ttl: ttl * 30,
        })
    }
}