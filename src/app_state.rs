use std::sync::Arc;

use crate::config::{database::DbConnection, redis::RedisConnection, Config};
use crate::repository::UserRepositoryImpl;
use crate::service::{UserService, AuthService};
use crate::utils::{JwtService, RedisService};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: DbConnection,
    pub redis_client: RedisConnection,
    pub user_service: Arc<UserService>,
    pub auth_service: Arc<AuthService>,
}

impl AppState {
    pub async fn new(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        // 初始化数据库连接
        let db = Arc::new(crate::config::database::create_connection(&config.database_url).await?);
        
        // 初始化Redis客户端
        let redis_client = Arc::new(crate::config::redis::create_redis_client(&config.redis_url)?);
        
        // 初始化JWT服务
        let jwt_service = JwtService::new(&config.jwt_secret);
        
        // 初始化Redis服务
        let redis_service = RedisService::new(&config.redis_url)?;
        
        // 初始化Repository
        let user_repo = UserRepositoryImpl::new((*db).clone());
        
        // 初始化Service
        let user_service = Arc::new(UserService::new(user_repo.clone()));
        let auth_service = Arc::new(AuthService::new(
            user_repo,
            jwt_service,
            redis_service,
            config.jwt_expiration_hours,
        ));

        Ok(AppState {
            config,
            db,
            redis_client,
            user_service,
            auth_service,
        })
    }
}
