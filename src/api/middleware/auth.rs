use std::convert::Infallible;
use warp::{Filter, Rejection, Reply};
use uuid::Uuid;

use crate::service::auth_service::AuthServiceTrait;
use crate::models::response::ErrorResponse;

pub fn auth_middleware(
    auth_service: impl AuthServiceTrait + Clone + Send + Sync + 'static,
) -> impl Filter<Extract = (Uuid,), Error = Rejection> + Clone {
    warp::header::<String>("authorization")
        .and_then(move |auth_header: String| {
            let auth_service = auth_service.clone();
            async move {
                if !auth_header.starts_with("Bearer ") {
                    return Err(warp::reject::custom(AuthError::InvalidToken));
                }

                let token = &auth_header[7..]; // 移除 "Bearer " 前缀
                
                match auth_service.verify_token(token).await {
                    Ok(user_id) => Ok(user_id),
                    Err(_) => Err(warp::reject::custom(AuthError::InvalidToken)),
                }
            }
        })
}

#[derive(Debug)]
pub enum AuthError {
    InvalidToken,
    MissingToken,
}

impl warp::reject::Reject for AuthError {}

pub async fn handle_auth_rejection(err: Rejection) -> Result<impl Reply, Infallible> {
    if let Some(AuthError::InvalidToken) = err.find() {
        let response = ErrorResponse::new("无效的认证token", Some("INVALID_TOKEN"));
        Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::UNAUTHORIZED,
        ))
    } else if let Some(AuthError::MissingToken) = err.find() {
        let response = ErrorResponse::new("缺少认证token", Some("MISSING_TOKEN"));
        Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::UNAUTHORIZED,
        ))
    } else {
        let response = ErrorResponse::new("认证失败", Some("AUTH_FAILED"));
        Ok(warp::reply::with_status(
            warp::reply::json(&response),
            warp::http::StatusCode::UNAUTHORIZED,
        ))
    }
}
