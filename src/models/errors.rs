use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("user already exists")]
    UserAlreadyExists,

    #[error("missing parameter: {0}")]
    MissingParameter(String),

    #[error("user not found")]
    NotFound,

    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("invalid or expired token")]
    InvalidToken,

    #[error("database error: {0}")]
    Database(#[from] mongodb::error::Error),

    #[error("invalid input")]
    InvalidInput(String),
}
