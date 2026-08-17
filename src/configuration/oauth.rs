use std::collections::HashMap;

pub struct OAuth2Config {
    pub google: Option<OAuth2ProviderConfig>,
    pub apple: Option<OAuth2ProviderConfig>,
}

pub struct OAuth2ProviderConfig {
    pub client_id: String,
    pub client_secret: Option<String>,
    pub authorize_url: String,
    pub access_token_url: String,
    pub redirect_url: String,
    pub default_scopes: Vec<String>,
    pub extra_params: HashMap<String, String>,
}

impl OAuth2Config {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            google: OAuth2ProviderConfig::from_env_prefix("GOOGLE"),
            apple: OAuth2ProviderConfig::from_env_prefix("APPLE"),
        })
    }
}

impl OAuth2ProviderConfig {
    fn from_env_prefix(prefix: &str) -> Option<Self> {
        let client_id = std::env::var(format!("{prefix}_CLIENT_ID")).ok()?;
        let authorize_url = std::env::var(format!("{prefix}_AUTHORIZE_URL")).ok()?;
        let access_token_url = std::env::var(format!("{prefix}_ACCESS_TOKEN_URL")).ok()?;
        let redirect_url = std::env::var(format!("{prefix}_REDIRECT_URL")).ok()?;

        let client_secret = std::env::var(format!("{prefix}_CLIENT_SECRET")).ok();

        let default_scopes = std::env::var(format!("{prefix}_SCOPES"))
            .unwrap_or_default()
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.trim().to_string())
            .collect();

        Some(Self {
            client_id,
            client_secret,
            authorize_url,
            access_token_url,
            redirect_url,
            default_scopes,
            extra_params: HashMap::new(),
        })
    }
}