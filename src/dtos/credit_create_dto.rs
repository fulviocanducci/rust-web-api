use validator::Validate;
use serde::{
    Serialize,
    Deserialize,
};

#[derive(Serialize, Deserialize, Validate)]
pub struct CreditCreateDto {
    #[validate(length(
        min = 3,
        message = "Nome obrigatório"
    ))]
    pub name: String,

    pub status: bool,
}