use redis::{Client, Connection, RedisResult};

#[derive(Clone)]
pub struct RedisService {
    client: Client,
}

impl RedisService {
    pub fn new(redis_url: &str) -> RedisResult<Self> {
        let client = Client::open(redis_url)?;
        Ok(Self { client })
    }

    pub async fn get_connection(&self) -> RedisResult<Connection> {
        self.client.get_connection()
    }

    pub async fn set(&self, key: &str, value: &str, ttl_seconds: Option<u64>) -> RedisResult<()> {
        let mut conn = self.get_connection().await?;
        
        if let Some(ttl) = ttl_seconds {
            redis::cmd("SETEX")
                .arg(key)
                .arg(ttl)
                .arg(value)
                .execute(&mut conn);
        } else {
            redis::cmd("SET")
                .arg(key)
                .arg(value)
                .execute(&mut conn);
        }
        
        Ok(())
    }

    pub async fn get(&self, key: &str) -> RedisResult<Option<String>> {
        let mut conn = self.get_connection().await?;
        let result: RedisResult<String> = redis::cmd("GET").arg(key).query(&mut conn);
        
        match result {
            Ok(value) => Ok(Some(value)),
            Err(e) if e.kind() == redis::ErrorKind::TypeError => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub async fn delete(&self, key: &str) -> RedisResult<()> {
        let mut conn = self.get_connection().await?;
        redis::cmd("DEL").arg(key).execute(&mut conn);
        Ok(())
    }

    pub async fn exists(&self, key: &str) -> RedisResult<bool> {
        let mut conn = self.get_connection().await?;
        let result: RedisResult<i32> = redis::cmd("EXISTS").arg(key).query(&mut conn);
        Ok(result? > 0)
    }
}
