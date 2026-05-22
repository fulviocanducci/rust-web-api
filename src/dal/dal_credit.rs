use sqlx::MySqlPool;

use crate::models::credit::{Credit};
use crate::dtos::credit_create_dto::{CreditCreateDto};

#[allow(dead_code)]
pub struct DalCredit {
    pub connection: MySqlPool,
}

#[allow(dead_code)]
impl DalCredit {

    pub fn new(connection: MySqlPool) -> Self {
        Self {
            connection,
        }
    }

    pub async fn get_all(&self) -> Vec<Credit> {
        let sql = "SELECT `id`, `name`, `status` FROM `credits` ORDER BY `name` ASC";
        let credits = sqlx::query_as::<_, Credit>(sql)
            .fetch_all(&self.connection)
            .await
            .unwrap();
        return credits;
    }

    pub async fn get(&self, id: u64) -> Option<Credit> {
        let sql = "SELECT `id`, `name`, `status` FROM `credits` WHERE `id`=?";
        let credit = sqlx::query_as::<_, Credit>(sql)
            .bind(id)
            .fetch_optional(&self.connection)
            .await
            .unwrap();
        return credit;
    }

    pub async fn create(&self, credit: CreditCreateDto) -> Option<Credit> {
        let sql = "INSERT INTO credits(name, status) VALUES(?,?)";
        let result = sqlx::query(sql)
            .bind(credit.name)
            .bind(credit.status)
            .execute(&self.connection)
            .await
            .unwrap();
        let id = result.last_insert_id();
        return self.get(id).await;
    }

}