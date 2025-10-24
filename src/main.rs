mod config;
mod models;
mod entity;
mod repository;
mod service;
mod api;
mod utils;
mod migration;
mod app_state;

use dotenv::dotenv;
use tracing::{info, error};
use tracing_subscriber;

use config::Config;
use app_state::AppState;
use api::routes::create_routes;
use api::middleware::auth::handle_auth_rejection;
use sea_orm_migration::MigratorTrait;
use warp::Filter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 加载环境变量
    dotenv().ok();

    // 初始化日志
    tracing_subscriber::fmt::init();

    info!("🚀 Rust后端服务器启动中...");

    // 加载配置
    let config = Config::from_env()?;
    info!("✅ 配置加载完成");

    // 初始化应用状态
    let app_state = AppState::new(config.clone()).await?;
    info!("✅ 数据库和Redis连接初始化完成");

    // 运行数据库迁移
    info!("🔄 运行数据库迁移...");
    let db = &*app_state.db;
    crate::migration::Migrator::up(db, None).await?;
    info!("✅ 数据库迁移完成");

    // 创建路由
    let routes = create_routes(
        (*app_state.auth_service).clone(),
        (*app_state.user_service).clone(),
    )
    .recover(handle_auth_rejection);

    info!("📡 服务器运行在 http://{}:{}", config.server_host, config.server_port);
    info!("🔗 可用端点:");
    info!("   GET /health - 健康检查");
    info!("   POST /auth/register - 用户注册");
    info!("   POST /auth/login - 用户登录");
    info!("   POST /auth/refresh - 刷新Token");
    info!("   POST /auth/logout - 用户登出");
    info!("   GET /users - 获取用户列表 (需要认证)");
    info!("   GET /users/{{id}} - 获取指定用户 (需要认证)");
    info!("   PUT /users/{{id}} - 更新用户信息 (需要认证)");
    info!("   DELETE /users/{{id}} - 删除用户 (需要认证)");

    // 启动服务器
    let server_addr = ([127, 0, 0, 1], config.server_port);
    warp::serve(routes)
        .run(server_addr)
        .await;

    Ok(())
}