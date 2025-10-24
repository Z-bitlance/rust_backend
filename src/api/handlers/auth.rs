use std::convert::Infallible;
use warp::{Reply, Rejection};
use validator::Validate;

use crate::models::dto::{RegisterRequest, LoginRequest, RefreshTokenRequest};
use crate::models::response::{ApiResponse, ErrorResponse};
use crate::service::auth_service::AuthServiceTrait;

pub async fn register(
    request: RegisterRequest,
    auth_service: impl AuthServiceTrait,
) -> Result<impl Reply, Infallible> {
    // 验证请求
    if let Err(validation_errors) = request.validate() {
        let error_msg = validation_errors
            .field_errors()
            .values()
            .flat_map(|errors| errors.iter())
            .map(|error| error.message.as_ref().map(|s| s.as_ref()).unwrap_or("validation error"))
            .collect::<Vec<_>>()
            .join(", ");
        
        let response = ErrorResponse::new(&format!("验证失败: {}", error_msg), Some("VALIDATION_ERROR"));
        return Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::BAD_REQUEST,
        ));
    }

    match auth_service.register(request).await {
        Ok(auth_response) => {
            let response = ApiResponse::success(auth_response, "注册成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::CREATED,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("REGISTRATION_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::BAD_REQUEST,
            ))
        }
    }
}

pub async fn login(
    request: LoginRequest,
    auth_service: impl AuthServiceTrait,
) -> Result<impl Reply, Infallible> {
    // 验证请求
    if let Err(validation_errors) = request.validate() {
        let error_msg = validation_errors
            .field_errors()
            .values()
            .flat_map(|errors| errors.iter())
            .map(|error| error.message.as_ref().map(|s| s.as_ref()).unwrap_or("validation error"))
            .collect::<Vec<_>>()
            .join(", ");
        
        let response = ErrorResponse::new(&format!("验证失败: {}", error_msg), Some("VALIDATION_ERROR"));
        return Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::BAD_REQUEST,
        ));
    }

    match auth_service.login(request).await {
        Ok(auth_response) => {
            let response = ApiResponse::success(auth_response, "登录成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("LOGIN_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::UNAUTHORIZED,
            ))
        }
    }
}

pub async fn refresh_token(
    request: RefreshTokenRequest,
    auth_service: impl AuthServiceTrait,
) -> Result<impl Reply, Infallible> {
    match auth_service.refresh_token(&request.refresh_token).await {
        Ok(token_response) => {
            let response = ApiResponse::success(token_response, "Token刷新成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("REFRESH_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::UNAUTHORIZED,
            ))
        }
    }
}

pub async fn logout(
    auth_header: String,
    auth_service: impl AuthServiceTrait,
) -> Result<impl Reply, Infallible> {
    if !auth_header.starts_with("Bearer ") {
        let response = ErrorResponse::new("无效的认证格式", Some("INVALID_AUTH_FORMAT"));
        return Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::BAD_REQUEST,
        ));
    }

    let token = &auth_header[7..]; // 移除 "Bearer " 前缀

    match auth_service.logout(token).await {
        Ok(_) => {
            let response: ApiResponse<()> = ApiResponse::success_without_data("登出成功");
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::OK,
            ))
        }
        Err(error) => {
            let response = ErrorResponse::new(&error, Some("LOGOUT_FAILED"));
            Ok(warp::reply::with_status(
                warp::reply::json(&response),
                warp::http::StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}
