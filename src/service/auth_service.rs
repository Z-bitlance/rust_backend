use async_trait::async_trait;
use uuid::Uuid;

use crate::models::dto::{RegisterRequest, LoginRequest, AuthResponse, TokenResponse};
use crate::models::user::UserResponse;
use crate::repository::{UserRepositoryImpl, traits::UserRepository};
use crate::utils::{jwt::JwtService, password::{hash_password, verify_password}};
use crate::utils::redis_client::RedisService;

#[derive(Clone)]
pub struct AuthService {
    user_repo: UserRepositoryImpl,
    jwt_service: JwtService,
    redis_service: RedisService,
    jwt_expiration_hours: u64,
}

impl AuthService {
    pub fn new(
        user_repo: UserRepositoryImpl,
        jwt_service: JwtService,
        redis_service: RedisService,
        jwt_expiration_hours: u64,
    ) -> Self {
        Self {
            user_repo,
            jwt_service,
            redis_service,
            jwt_expiration_hours,
        }
    }
}

#[async_trait]
pub trait AuthServiceTrait: Send + Sync {
    async fn register(&self, request: RegisterRequest) -> Result<AuthResponse, String>;
    async fn login(&self, request: LoginRequest) -> Result<AuthResponse, String>;
    async fn refresh_token(&self, refresh_token: &str) -> Result<TokenResponse, String>;
    async fn logout(&self, access_token: &str) -> Result<(), String>;
    async fn verify_token(&self, token: &str) -> Result<Uuid, String>;
}

#[async_trait]
impl AuthServiceTrait for AuthService {
    async fn register(&self, request: RegisterRequest) -> Result<AuthResponse, String> {
        // 检查邮箱是否已存在
        if self.user_repo.find_by_email(&request.email).await.map_err(|e| e.to_string())?.is_some() {
            return Err("邮箱已存在".to_string());
        }

        // 检查用户名是否已存在
        if self.user_repo.find_by_username(&request.username).await.map_err(|e| e.to_string())?.is_some() {
            return Err("用户名已存在".to_string());
        }

        // 加密密码
        let password_hash = hash_password(&request.password).map_err(|e| e.to_string())?;

        // 创建用户
        let user = crate::models::user::User {
            id: Uuid::new_v4(),
            username: request.username,
            email: request.email,
            password_hash,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let created_user = self.user_repo.create(&user).await.map_err(|e| e.to_string())?;
        let user_response = UserResponse::from(created_user);

        // 生成token
        let access_token = self.jwt_service.generate_token(
            user_response.id,
            user_response.email.clone(),
            user_response.username.clone(),
            self.jwt_expiration_hours,
        ).map_err(|e| e.to_string())?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: self.jwt_expiration_hours * 3600,
            user: user_response,
        })
    }

    async fn login(&self, request: LoginRequest) -> Result<AuthResponse, String> {
        // 查找用户
        let user = self.user_repo.find_by_email(&request.email).await.map_err(|e| e.to_string())?
            .ok_or_else(|| "用户不存在或密码错误".to_string())?;

        // 验证密码
        if !verify_password(&request.password, &user.password_hash).map_err(|e| e.to_string())? {
            return Err("用户不存在或密码错误".to_string());
        }

        let user_response = UserResponse::from(user);

        // 生成token
        let access_token = self.jwt_service.generate_token(
            user_response.id,
            user_response.email.clone(),
            user_response.username.clone(),
            self.jwt_expiration_hours,
        ).map_err(|e| e.to_string())?;

        Ok(AuthResponse {
            access_token,
            token_type: "Bearer".to_string(),
            expires_in: self.jwt_expiration_hours * 3600,
            user: user_response,
        })
    }

    async fn refresh_token(&self, refresh_token: &str) -> Result<TokenResponse, String> {
        // 验证refresh token
        let claims = self.jwt_service.verify_token(refresh_token).map_err(|_| "无效的refresh token".to_string())?;
        
        // 检查token是否在黑名单中
        let blacklist_key = format!("blacklist:{}", refresh_token);
        if self.redis_service.exists(&blacklist_key).await.map_err(|e| e.to_string())? {
            return Err("token已被撤销".to_string());
        }

        // 查找用户
        let user = self.user_repo.find_by_id(claims.sub).await.map_err(|e| e.to_string())?
            .ok_or_else(|| "用户不存在".to_string())?;

        // 生成新的access token
        let new_access_token = self.jwt_service.generate_token(
            user.id,
            user.email.clone(),
            user.username.clone(),
            self.jwt_expiration_hours,
        ).map_err(|e| e.to_string())?;

        // 生成新的refresh token
        let new_refresh_token = self.jwt_service.generate_token(
            user.id,
            user.email.clone(),
            user.username.clone(),
            self.jwt_expiration_hours * 7, // refresh token有效期更长
        ).map_err(|e| e.to_string())?;

        // 将旧的refresh token加入黑名单
        let blacklist_ttl = self.jwt_expiration_hours * 7 * 3600;
        self.redis_service.set(&blacklist_key, "1", Some(blacklist_ttl)).await.map_err(|e| e.to_string())?;

        Ok(TokenResponse {
            access_token: new_access_token,
            refresh_token: new_refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.jwt_expiration_hours * 3600,
        })
    }

    async fn logout(&self, access_token: &str) -> Result<(), String> {
        // 将token加入黑名单
        let blacklist_key = format!("blacklist:{}", access_token);
        let ttl = self.jwt_expiration_hours * 3600;
        self.redis_service.set(&blacklist_key, "1", Some(ttl)).await.map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn verify_token(&self, token: &str) -> Result<Uuid, String> {
        // 检查token是否在黑名单中
        let blacklist_key = format!("blacklist:{}", token);
        if self.redis_service.exists(&blacklist_key).await.map_err(|e| e.to_string())? {
            return Err("token已被撤销".to_string());
        }

        // 验证token
        let claims = self.jwt_service.verify_token(token).map_err(|_| "无效的token".to_string())?;
        Ok(claims.sub)
    }
}
