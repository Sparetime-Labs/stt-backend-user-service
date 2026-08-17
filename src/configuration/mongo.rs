use crate::configuration::require_env;

pub struct MongoConfig {
    pub connection_string: String,
    pub database: String,
}

impl MongoConfig {
    pub fn from_env() -> Result<Self, String> {
        Ok(Self {
            connection_string: require_env("MONGO_CONNECTION_STRING")?,
            database: require_env("MONGO_DATABASE")?,
        })
    }
}