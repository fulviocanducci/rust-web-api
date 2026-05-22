use axum::{
    Json,
    Router,
    routing::get,
    routing::post,
    debug_handler
};

mod models;
use models::credit::Credit;
use models::credit::CreditCreateDto;

mod database;
use database::mysql::get_connection;

mod dal;
use dal::dal_credit::DalCredit;

#[tokio::main]
async fn main() {

    //let connection = get_connection().await;
    //let dal_credit = DalCredit::new(connection);


    let app = Router::new()
        .route("/api/credit", get(get_credit))
        .route("/api/credit", post(post_credit));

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
async fn get_credit() -> Json<Vec<Credit>> {
    let connection = get_connection().await;
    let dal = DalCredit::new(connection);
    let credits = dal.get_all().await;
    Json(credits)
}

async fn post_credit(Json(credit): Json<CreditCreateDto>)-> Json<CreditCreateDto> {

    return Json(credit);
}
