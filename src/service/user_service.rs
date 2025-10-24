use async_trait::async_trait;
use uuid::Uuid;
use chrono::Utc;

use crate::models::user::{User, UserResponse};
use crate::repository::{UserRepositoryImpl, traits::UserRepository};
use crate::utils::password::hash_password;

#[derive(Clone)]
pub struct UserService {
    user_repo: UserRepositoryImpl,
}

impl UserService {
    pub fn new(user_repo: UserRepositoryImpl) -> Self {
        Self { user_repo }
    }
}

#[async_trait]
pub trait UserServiceTrait: Send + Sync {
    async fn create_user(&self, username: String, email: String, password: String) -> Result<UserResponse, String>;
    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<UserResponse>, String>;
    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserResponse>, String>;
    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserResponse>, String>;
    async fn update_user(&self, id: Uuid, username: Option<String>, email: Option<String>) -> Result<Option<UserResponse>, String>;
    async fn delete_user(&self, id: Uuid) -> Result<bool, String>;
    async fn list_users(&self, limit: u64, offset: u64) -> Result<Vec<UserResponse>, String>;
}

#[async_trait]
impl UserServiceTrait for UserService {
    async fn create_user(&self, username: String, email: String, password: String) -> Result<UserResponse, String> {
        // 检查用户名是否已存在
        if self.user_repo.find_by_username(&username).await.map_err(|e| e.to_string())?.is_some() {
            return Err("用户名已存在".to_string());
        }

        // 检查邮箱是否已存在
        if self.user_repo.find_by_email(&email).await.map_err(|e| e.to_string())?.is_some() {
            return Err("邮箱已存在".to_string());
        }

        // 加密密码
        let password_hash = hash_password(&password).map_err(|e| e.to_string())?;

        // 创建用户
        let user = User {
            id: Uuid::new_v4(),
            username,
            email,
            password_hash,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let created_user = self.user_repo.create(&user).await.map_err(|e| e.to_string())?;
        Ok(UserResponse::from(created_user))
    }

    async fn get_user_by_id(&self, id: Uuid) -> Result<Option<UserResponse>, String> {
        let user = self.user_repo.find_by_id(id).await.map_err(|e| e.to_string())?;
        Ok(user.map(UserResponse::from))
    }

    async fn get_user_by_email(&self, email: &str) -> Result<Option<UserResponse>, String> {
        let user = self.user_repo.find_by_email(email).await.map_err(|e| e.to_string())?;
        Ok(user.map(UserResponse::from))
    }

    async fn get_user_by_username(&self, username: &str) -> Result<Option<UserResponse>, String> {
        let user = self.user_repo.find_by_username(username).await.map_err(|e| e.to_string())?;
        Ok(user.map(UserResponse::from))
    }

    async fn update_user(&self, id: Uuid, username: Option<String>, email: Option<String>) -> Result<Option<UserResponse>, String> {
        let mut user = match self.user_repo.find_by_id(id).await.map_err(|e| e.to_string())? {
            Some(user) => user,
            None => return Ok(None),
        };

        // 检查用户名是否已被其他用户使用
        if let Some(ref new_username) = username {
            if let Some(existing_user) = self.user_repo.find_by_username(new_username).await.map_err(|e| e.to_string())? {
                if existing_user.id != id {
                    return Err("用户名已被其他用户使用".to_string());
                }
            }
            user.username = new_username.clone();
        }

        // 检查邮箱是否已被其他用户使用
        if let Some(ref new_email) = email {
            if let Some(existing_user) = self.user_repo.find_by_email(new_email).await.map_err(|e| e.to_string())? {
                if existing_user.id != id {
                    return Err("邮箱已被其他用户使用".to_string());
                }
            }
            user.email = new_email.clone();
        }

        user.updated_at = Utc::now();

        let updated_user = self.user_repo.update(&user).await.map_err(|e| e.to_string())?;
        Ok(Some(UserResponse::from(updated_user)))
    }

    async fn delete_user(&self, id: Uuid) -> Result<bool, String> {
        match self.user_repo.find_by_id(id).await.map_err(|e| e.to_string())? {
            Some(_) => {
                self.user_repo.delete(id).await.map_err(|e| e.to_string())?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    async fn list_users(&self, limit: u64, offset: u64) -> Result<Vec<UserResponse>, String> {
        let users = self.user_repo.list(limit, offset).await.map_err(|e| e.to_string())?;
        Ok(users.into_iter().map(UserResponse::from).collect())
    }
}
