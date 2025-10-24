use std::convert::Infallible;
use warp::{Reply, Rejection};
use uuid::Uuid;

use crate::models::response::{ApiResponse, ErrorResponse};
use crate::service::user_service::UserServiceTrait;

pub async fn get_user(
    user_id: Uuid,
    user_service: impl UserServiceTrait,
) -> Result<impl Reply, Infallible> {
    match user_service.get_user_by_id(user_id).await {
        Ok(Some(user)) => {
            let response = ApiResponse::success(user, "获取用户信息成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Ok(None) => {
            let response = ErrorResponse::new("用户不存在", Some("USER_NOT_FOUND"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::NOT_FOUND,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("GET_USER_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}

pub async fn list_users(
    user_service: impl UserServiceTrait,
) -> Result<impl Reply, Infallible> {
    match user_service.list_users(10, 0).await {
        Ok(users) => {
            let response = ApiResponse::success(users, "获取用户列表成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("LIST_USERS_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}

pub async fn update_user(
    user_id: Uuid,
    update_data: serde_json::Value,
    user_service: impl UserServiceTrait,
) -> Result<impl Reply, Infallible> {
    let username = update_data.get("username").and_then(|v| v.as_str()).map(|s| s.to_string());
    let email = update_data.get("email").and_then(|v| v.as_str()).map(|s| s.to_string());

    match user_service.update_user(user_id, username, email).await {
        Ok(Some(user)) => {
            let response = ApiResponse::success(user, "更新用户信息成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Ok(None) => {
            let response = ErrorResponse::new("用户不存在", Some("USER_NOT_FOUND"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::NOT_FOUND,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("UPDATE_USER_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::BAD_REQUEST,
            ))
        }
    }
}

pub async fn delete_user(
    user_id: Uuid,
    user_service: impl UserServiceTrait,
) -> Result<impl Reply, Infallible> {
    match user_service.delete_user(user_id).await {
        Ok(true) => {
            let response: ApiResponse<()> = ApiResponse::success_without_data("删除用户成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Ok(false) => {
            let response = ErrorResponse::new("用户不存在", Some("USER_NOT_FOUND"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::NOT_FOUND,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("DELETE_USER_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}
