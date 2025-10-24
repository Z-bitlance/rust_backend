use redis::{Client, Connection};
use std::sync::Arc;

pub type RedisConnection = Arc<Client>;

pub fn create_redis_client(redis_url: &str) -> Result<Client, redis::RedisError> {
    Client::open(redis_url)
}
