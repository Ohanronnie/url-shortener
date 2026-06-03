use std::env;

use actix_web::{App, HttpResponse, HttpServer, Responder, error, post, web};
use dotenvy::dotenv;
use serde::Serialize;
use sqlx::PgPool;
mod routes;
mod utils;
#[derive(Clone)]
struct AppState {
    app_name: String,
    pool: PgPool,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    message: String,
    error: String,
}
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("Database url not in .env");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT secret not in .env");

    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to database.");
    let app_state = AppState {
        app_name: "URL Shortener".into(),
        pool: pool,
    };

    let json_handler = web::JsonConfig::default().error_handler(|err, _req| {
        let response = ErrorResponse {
            message: "Invalid JSON".into(),
            error: err.to_string(),
        };
        error::InternalError::from_response(err, HttpResponse::BadRequest().json(response)).into()
    });

    let server = HttpServer::new(move || {
        App::new()
            .app_data(json_handler.clone())
            .app_data(web::Data::new(app_state.clone()))
            .configure(routes::config)
    })
    .bind(("127.0.0.1", 2345))?;
    println!("Server started at port {}", 2345);
    server.run().await?;

    Ok(())
}
