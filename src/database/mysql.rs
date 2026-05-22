use sqlx::MySqlPool;

pub async fn get_connection() -> MySqlPool {
    MySqlPool::connect(
        "mysql://rust:123456@192.168.2.65/db"
    )
    .await
    .unwrap()
}