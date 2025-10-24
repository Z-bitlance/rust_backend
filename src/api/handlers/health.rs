use std::convert::Infallible;
use warp::Reply;

use crate::models::response::ApiResponse;

pub async fn health_check() -> Result<impl Reply, Infallible> {
    let response: ApiResponse<()> = ApiResponse::success_without_data("服务运行正常");
    Ok(warp::reply::json(&response))
}
