use async_trait::async_trait;
use uuid::Uuid;
use crate::models::user::User;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: &User) -> Result<User, sea_orm::DbErr>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, sea_orm::DbErr>;
    async fn find_by_email(&self, email: &str) -> Result<Option<User>, sea_orm::DbErr>;
    async fn find_by_username(&self, username: &str) -> Result<Option<User>, sea_orm::DbErr>;
    async fn update(&self, user: &User) -> Result<User, sea_orm::DbErr>;
    async fn delete(&self, id: Uuid) -> Result<(), sea_orm::DbErr>;
    async fn list(&self, limit: u64, offset: u64) -> Result<Vec<User>, sea_orm::DbErr>;
}
