use serde::{
    Serialize,
    Deserialize,
};
use sqlx::FromRow;

#[derive(Serialize, Deserialize, FromRow)]
pub struct Credit {
    pub id: i32,
    pub name: String,
    pub status: bool,
}

#[derive(Serialize, Deserialize)]
pub struct CreditCreateDto {
    pub name: String,
    pub status: bool,
}