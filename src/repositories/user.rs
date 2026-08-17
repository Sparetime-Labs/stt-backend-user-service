use mongodb::bson::{doc, from_document, oid::ObjectId, to_document, Document};
use crate::models::errors::AppError;
use crate::models::user::{IdentifiedUser, User};
use mongodb::{Collection, Database};
use mongodb::options::ReturnDocument;
use crate::models::errors::AppError::*;
use crate::security::hash_password;

pub struct MongoUserRepository {
    collection: Collection<User>,
    db: Database,
}

impl MongoUserRepository {
    pub fn new(db: Database) -> Self {
        Self {
            collection: db.collection("users"),
            db,
        }
    }
}

pub trait UserRepository {
    async fn create(&self, user: &User) -> Result<String, AppError>;
    async fn get_by_id(&self, id: &str) -> Result<IdentifiedUser, AppError>;
    async fn get_by_username(&self, username: &str) -> Result<IdentifiedUser, AppError>;
    async fn get_by_email(&self, email: &str) -> Result<IdentifiedUser, AppError>;
    async fn update(&self, id: &str, user: &User) -> Result<IdentifiedUser, AppError>;
    async fn update_password(&self, id: &str, new_password: &str) -> Result<(), AppError>;
    async fn delete(&self, id: &str) -> Result<(), AppError>;
}

impl UserRepository for MongoUserRepository {
    async fn create(&self, user: &User) -> Result<String, AppError> {
        if user.username.is_empty() || user.email.is_empty() || user.password.is_empty() {
            return Err(InvalidInput("Username, email, and password cannot be empty".to_string()));
        }

        if self.get_by_email(&user.email).await.is_ok() {
            return Err(UserAlreadyExists);
        }
        if self.get_by_username(&user.username).await.is_ok() {
            return Err(UserAlreadyExists);
        }

        let mut user = user.clone();
        user.password = hash_password(&user.password)?;

        let result = self.collection.insert_one(&user).await?;
        let id = result.inserted_id.as_object_id().ok_or(NotFound)?.to_hex();
        Ok(id)
    }

    async fn get_by_id(&self, id: &str) -> Result<IdentifiedUser, AppError> {
       let oid = ObjectId::parse_str(id)
           .map_err(|_| NotFound)?;

        let user = self.collection.find_one(doc! { "_id": oid }).await?
            .ok_or(NotFound)?;

        Ok(IdentifiedUser{ id: id.to_string(), user })
    }

    async fn get_by_username(&self, username: &str) -> Result<IdentifiedUser, AppError> {
        let doc = self.db
            .collection::<Document>("users")
            .find_one(doc! { "username": username })
            .await?
            .ok_or(NotFound)?;

        let id = doc.get_object_id("_id")
            .map_err(|_| NotFound)?
            .to_hex();

        let user: User = from_document(doc)
            .map_err(|_| NotFound)?;

        Ok(IdentifiedUser { id, user })
    }

    async fn get_by_email(&self, email: &str) -> Result<IdentifiedUser, AppError> {
        let doc = self.db
            .collection::<Document>("users")
            .find_one( doc! {"email": email })
            .await?
            .ok_or(NotFound)?;

        let id = doc.get_object_id("_id")
            .map_err(|_| NotFound)?
            .to_hex();

        let user: User = from_document(doc)
            .map_err(|_| NotFound)?;

        Ok(IdentifiedUser { id, user })
    }

    async fn update(&self, id: &str, user: &User) -> Result<IdentifiedUser, AppError> {
        let oid = ObjectId::parse_str(id).map_err(|_| NotFound)?;

        let mut fields = to_document(user).map_err(|_| InvalidInput("Invalid user".to_string()))?;
        fields.remove("password");

        let doc = self.db
            .collection::<Document>("users")
            .find_one_and_update(doc! { "_id": oid }, doc! { "$set": fields })
            .return_document(ReturnDocument::After)
            .await?
            .ok_or(NotFound)?;

        let id = doc.get_object_id("_id")
            .map_err(|_| NotFound)?
            .to_hex();

        let user: User = from_document(doc)
            .map_err(|_| NotFound)?;

        Ok(IdentifiedUser { id, user })
    }

    async fn update_password(&self, id: &str, new_password: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(id).map_err(|_| NotFound)?;
        let hashed = hash_password(new_password)?;

        let result = self.collection
            .update_one(doc! { "_id": oid }, doc! { "$set": { "password": hashed } })
            .await?;

        if result.matched_count == 0 {
            return Err(NotFound);
        }

        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<(), AppError> {
        let oid = ObjectId::parse_str(id).map_err(|_| NotFound)?;

        let result = self.collection.delete_one(doc! { "_id": oid }).await?;

        if result.deleted_count == 0 {
            return Err(NotFound);
        }

        Ok(())
    }
}