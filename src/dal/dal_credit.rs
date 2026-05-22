use sqlx::MySqlPool;

use crate::models::credit::Credit;
pub struct DalCredit {
    pub connection: MySqlPool,
}

impl DalCredit {
    pub fn new(connection: MySqlPool) -> Self {
        Self {
            connection,
        }
    }

     pub async fn get_all(&self) -> Vec<Credit> {

        let credits = sqlx::query_as::<_, Credit>(
            "SELECT id, name, status FROM credits"
        )
        .fetch_all(&self.connection)
        .await
        .unwrap();

        credits

    }
}