use async_trait::async_trait;
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, ColumnTrait, QuerySelect};
use uuid::Uuid;
use chrono::Utc;

use crate::models::user::User;
use crate::repository::traits::UserRepository;
use crate::entity::users::{self, Entity as Users};

#[derive(Clone)]
pub struct UserRepositoryImpl {
    db: DatabaseConnection,
}

impl UserRepositoryImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn create(&self, user: &User) -> Result<User, sea_orm::DbErr> {
        let active_model = users::ActiveModel {
            id: sea_orm::Set(user.id),
            username: sea_orm::Set(user.username.clone()),
            email: sea_orm::Set(user.email.clone()),
            password_hash: sea_orm::Set(user.password_hash.clone()),
            created_at: sea_orm::Set(user.created_at.into()),
            updated_at: sea_orm::Set(user.updated_at.into()),
        };

        let result = Users::insert(active_model).exec(&self.db).await?;
        
        // 重新查询以获取完整记录
        self.find_by_id(user.id).await.map(|opt| opt.unwrap())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, sea_orm::DbErr> {
        let user = Users::find_by_id(id).one(&self.db).await?;
        
        Ok(user.map(|model| User {
            id: model.id,
            username: model.username,
            email: model.email,
            password_hash: model.password_hash,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, sea_orm::DbErr> {
        let user = Users::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await?;
        
        Ok(user.map(|model| User {
            id: model.id,
            username: model.username,
            email: model.email,
            password_hash: model.password_hash,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }))
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, sea_orm::DbErr> {
        let user = Users::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await?;
        
        Ok(user.map(|model| User {
            id: model.id,
            username: model.username,
            email: model.email,
            password_hash: model.password_hash,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }))
    }

    async fn update(&self, user: &User) -> Result<User, sea_orm::DbErr> {
        let active_model = users::ActiveModel {
            id: sea_orm::Set(user.id),
            username: sea_orm::Set(user.username.clone()),
            email: sea_orm::Set(user.email.clone()),
            password_hash: sea_orm::Set(user.password_hash.clone()),
            created_at: sea_orm::Set(user.created_at.into()),
            updated_at: sea_orm::Set(Utc::now().into()),
        };

        Users::update(active_model).exec(&self.db).await?;
        
        // 重新查询以获取更新后的记录
        self.find_by_id(user.id).await.map(|opt| opt.unwrap())
    }

    async fn delete(&self, id: Uuid) -> Result<(), sea_orm::DbErr> {
        Users::delete_by_id(id).exec(&self.db).await?;
        Ok(())
    }

    async fn list(&self, limit: u64, offset: u64) -> Result<Vec<User>, sea_orm::DbErr> {
        let users = Users::find()
            .limit(limit)
            .offset(offset)
            .all(&self.db)
            .await?;
        
        Ok(users.into_iter().map(|model| User {
            id: model.id,
            username: model.username,
            email: model.email,
            password_hash: model.password_hash,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }).collect())
    }
}
