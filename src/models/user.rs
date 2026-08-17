use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

fn default_created_at() -> DateTime<Utc> {
    Utc::now()
}

fn default_currency() -> Option<String> {
    Some("GBP".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub email: String,
    pub password: String,
    #[serde(default = "default_created_at")]
    pub created_at: DateTime<Utc>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub location: Option<String>,
    #[serde(default = "default_currency")]
    pub user_selected_currency: Option<String>,
    pub email_notification: bool,
    pub push_notification: bool,
    pub dark_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserID {
    pub id: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentifiedUser {
    pub id: String,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentifiedUserWithToken {
    pub token: String,
    pub identified_user: IdentifiedUser,
    pub expiration: i64,
    pub refresh_token: Option<String>,
    pub refresh_expiration: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserLogin {
    pub user: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserRegister {
    pub username: String,
    pub email: String,
    pub password: String,
}

impl UserRegister {
    pub fn into_user(self) -> User {
        User {
            username: self.username,
            email: self.email,
            password: self.password,
            created_at: Utc::now(),
            first_name: None,
            last_name: None,
            location: None,
            user_selected_currency: Some("GBP".to_string()),
            email_notification: false,
            push_notification: false,
            dark_mode: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}
