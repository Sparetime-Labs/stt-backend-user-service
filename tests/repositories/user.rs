use chrono::Utc;
use mongodb::Client;
use testcontainers_modules::{mongo::Mongo, testcontainers::runners::AsyncRunner};

use stt_backend_user_service::models::errors::AppError;
use stt_backend_user_service::models::user::User;
use stt_backend_user_service::repositories::user::{MongoUserRepository, UserRepository};
use stt_backend_user_service::security::verify_password;

fn sample_user(username: &str, email: &str) -> User {
    User {
        username: username.to_string(),
        email: email.to_string(),
        password: "super-secret-password".to_string(),
        created_at: Utc::now(),
        first_name: Some("Ada".to_string()),
        last_name: Some("Lovelace".to_string()),
        location: None,
        user_selected_currency: Some("GBP".to_string()),
        email_notification: false,
        push_notification: false,
        dark_mode: false,
    }
}

async fn repository() -> (testcontainers_modules::testcontainers::ContainerAsync<Mongo>, MongoUserRepository) {
    let node = Mongo::default().start().await.expect("failed to start mongo container");
    let host = node.get_host().await.expect("failed to get host");
    let port = node.get_host_port_ipv4(27017).await.expect("failed to get port");

    let client = Client::with_uri_str(format!("mongodb://{host}:{port}/"))
        .await
        .expect("failed to connect to mongo");
    let db = client.database("user_service_test");

    (node, MongoUserRepository::new(db))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn create_hashes_password_and_get_by_id_round_trips() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");

        let id = repo.create(&user).await.expect("create should succeed");
        let fetched = repo.get_by_id(&id).await.expect("get_by_id should succeed");

        assert_eq!(fetched.user.username, "ada");
        assert_ne!(fetched.user.password, "super-secret-password");
        assert!(verify_password("super-secret-password", &fetched.user.password).unwrap());
    }

    #[tokio::test]
    async fn get_by_username_finds_user() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        let id = repo.create(&user).await.expect("create should succeed");

        let fetched = repo
            .get_by_username("ada")
            .await
            .expect("get_by_username should succeed");
        assert_eq!(fetched.id, id);
        assert_eq!(fetched.user.email, "ada@example.com");

        let err = repo.get_by_username("nonexistent").await.unwrap_err();
        assert!(matches!(err, AppError::NotFound));
    }

    #[tokio::test]
    async fn get_by_email_finds_user() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        let id = repo.create(&user).await.expect("create should succeed");

        let fetched = repo
            .get_by_email("ada@example.com")
            .await
            .expect("get_by_email should succeed");
        assert_eq!(fetched.id, id);
        assert_eq!(fetched.user.username, "ada");

        let err = repo.get_by_email("nonexistent@example.com").await.unwrap_err();
        assert!(matches!(err, AppError::NotFound));
    }

    #[tokio::test]
    async fn create_rejects_duplicate_username_or_email() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        repo.create(&user).await.expect("first create should succeed");

        let duplicate_email = sample_user("grace", "ada@example.com");
        let err = repo.create(&duplicate_email).await.unwrap_err();
        assert!(matches!(err, AppError::UserAlreadyExists));

        let duplicate_username = sample_user("ada", "grace@example.com");
        let err = repo.create(&duplicate_username).await.unwrap_err();
        assert!(matches!(err, AppError::UserAlreadyExists));
    }

    #[tokio::test]
    async fn update_changes_fields_but_leaves_password_untouched() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        let id = repo.create(&user).await.expect("create should succeed");
        let original = repo.get_by_id(&id).await.expect("get_by_id should succeed");

        let mut updated = original.user.clone();
        updated.first_name = Some("Grace".to_string());
        updated.dark_mode = true;
        updated.password = "attempted-password-override".to_string();

        let result = repo.update(&id, &updated).await.expect("update should succeed");

        assert_eq!(result.user.first_name, Some("Grace".to_string()));
        assert!(result.user.dark_mode);
        assert_eq!(result.user.password, original.user.password);
    }

    #[tokio::test]
    async fn update_password_hashes_new_password() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        let id = repo.create(&user).await.expect("create should succeed");

        repo.update_password(&id, "brand-new-password")
            .await
            .expect("update_password should succeed");

        let fetched = repo.get_by_id(&id).await.expect("get_by_id should succeed");
        assert_ne!(fetched.user.password, "brand-new-password");
        assert!(verify_password("brand-new-password", &fetched.user.password).unwrap());
    }

    #[tokio::test]
    async fn delete_removes_user() {
        let (_node, repo) = repository().await;
        let user = sample_user("ada", "ada@example.com");
        let id = repo.create(&user).await.expect("create should succeed");

        repo.delete(&id).await.expect("delete should succeed");

        let err = repo.get_by_id(&id).await.unwrap_err();
        assert!(matches!(err, AppError::NotFound));

        let err = repo.delete(&id).await.unwrap_err();
        assert!(matches!(err, AppError::NotFound));
    }
}
