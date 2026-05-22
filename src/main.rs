use validator::Validate;
use axum::{
    Json,
    Router,
    routing::get,
    routing::post,
    debug_handler,
    http::StatusCode,
    extract::Path
};

mod models;
use models::credit::Credit;

mod validation;
use validation::validation::ValidationErrorResponse;
use validation::validation::validation_error_response;

mod dtos;
use dtos::credit_create_dto::CreditCreateDto;

mod database;
use database::mysql::get_connection;

mod dal;
use dal::dal_credit::DalCredit;
use sqlx::MySql;
use sqlx::Pool;

#[tokio::main]
async fn main() {

    //let connection = get_connection().await;
    //let dal_credit = DalCredit::new(connection);

    let app = Router::new()
        .route("/api/credit", get(get_credit))
        .route("/api/credit", post(post_credit))
        .route("/api/credit/{id}", get(get_credit_id));

    let listener = tokio::net::TcpListener
        ::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("Servidor rodando");

    axum::serve(listener, app)
        .await
        .unwrap();

}

#[debug_handler]
async fn get_credit() -> Result<Json<Vec<Credit>>, StatusCode> {
    let conn: Pool<MySql> = get_connection().await;
    let dal: DalCredit = DalCredit::new(conn);
    let credits: Vec<Credit> = dal.get_all().await;
    return Ok(Json(credits));
}

#[debug_handler]
async fn get_credit_id(Path(id): Path<u64>) -> Result<Json<Credit>, StatusCode> {
    let conn: Pool<MySql> = get_connection().await;
    let dal: DalCredit = DalCredit::new(conn);
    let credit: Option<Credit> = dal.get(id).await;
    return match credit {
        Some(c) => Ok(Json(c)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[debug_handler]
async fn post_credit(Json(credit_create_dto): Json<CreditCreateDto>) -> Result<(StatusCode, Json<Option<Credit>>), (StatusCode, Json<ValidationErrorResponse>)> {
    if let Err(errors) = credit_create_dto.validate(){
        return Err(
            validation_error_response(errors)
        );
    }
    let conn:Pool<MySql> = get_connection().await;
    let dal: DalCredit = DalCredit::new(conn);
    let credit: Option<Credit> = dal.create(credit_create_dto).await;
    return Ok((StatusCode::CREATED, Json(credit)));
}