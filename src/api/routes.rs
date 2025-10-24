use warp::Filter;
use uuid::Uuid;

use crate::api::handlers::{health, auth, user};
use crate::api::middleware::auth as auth_middleware;
use crate::models::dto::{RegisterRequest, LoginRequest, RefreshTokenRequest};
use crate::service::{auth_service::AuthServiceTrait, user_service::UserServiceTrait};

pub fn create_routes(
    auth_service: impl AuthServiceTrait + Clone + Send + Sync + 'static,
    user_service: impl UserServiceTrait + Clone + Send + Sync + 'static,
) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    let auth_service_clone = auth_service.clone();
    let user_service_clone = user_service.clone();
    let auth_service_clone2 = auth_service.clone();
    let auth_service_clone3 = auth_service.clone();
    let auth_service_clone4 = auth_service.clone();
    let user_service_clone2 = user_service.clone();
    let user_service_clone3 = user_service.clone();
    let user_service_clone4 = user_service.clone();

    // 健康检查路由
    let health_route = warp::path("health")
        .and(warp::get())
        .and_then(health::health_check);

    // 认证路由
    let register_route = warp::path("auth")
        .and(warp::path("register"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(move |request: RegisterRequest| {
            let auth_service = auth_service.clone();
            auth::register(request, auth_service)
        });

    let login_route = warp::path("auth")
        .and(warp::path("login"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(move |request: LoginRequest| {
            let auth_service = auth_service_clone2.clone();
            auth::login(request, auth_service)
        });

    let refresh_route = warp::path("auth")
        .and(warp::path("refresh"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(move |request: RefreshTokenRequest| {
            let auth_service = auth_service_clone3.clone();
            auth::refresh_token(request, auth_service)
        });

    let logout_route = warp::path("auth")
        .and(warp::path("logout"))
        .and(warp::post())
        .and(warp::header::<String>("authorization"))
        .and_then(move |auth_header: String| {
            let auth_service = auth_service_clone4.clone();
            auth::logout(auth_header, auth_service)
        });

    // 用户路由（需要认证）
    let get_user_route = warp::path("users")
        .and(warp::path::param::<Uuid>())
        .and(warp::get())
        .and(auth_middleware::auth_middleware(auth_service_clone.clone()))
        .and_then(move |user_id: Uuid, _current_user_id: Uuid| {
            let user_service = user_service_clone.clone();
            user::get_user(user_id, user_service)
        });

    let list_users_route = warp::path("users")
        .and(warp::get())
        .and(auth_middleware::auth_middleware(auth_service_clone.clone()))
        .and_then(move |_current_user_id: Uuid| {
            let user_service = user_service_clone2.clone();
            user::list_users(user_service)
        });

    let update_user_route = warp::path("users")
        .and(warp::path::param::<Uuid>())
        .and(warp::put())
        .and(warp::body::json())
        .and(auth_middleware::auth_middleware(auth_service_clone.clone()))
        .and_then(move |user_id: Uuid, update_data: serde_json::Value, _current_user_id: Uuid| {
            let user_service = user_service_clone3.clone();
            user::update_user(user_id, update_data, user_service)
        });

    let delete_user_route = warp::path("users")
        .and(warp::path::param::<Uuid>())
        .and(warp::delete())
        .and(auth_middleware::auth_middleware(auth_service_clone.clone()))
        .and_then(move |user_id: Uuid, _current_user_id: Uuid| {
            let user_service = user_service_clone4.clone();
            user::delete_user(user_id, user_service)
        });

    // 组合所有路由
    health_route
        .or(register_route)
        .or(login_route)
        .or(refresh_route)
        .or(logout_route)
        .or(get_user_route)
        .or(list_users_route)
        .or(update_user_route)
        .or(delete_user_route)
        .with(warp::cors()
            .allow_any_origin()
            .allow_headers(vec!["content-type", "authorization"])
            .allow_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"]))
}
