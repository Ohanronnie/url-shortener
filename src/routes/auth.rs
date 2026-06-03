use crate::utils::password::hash_password;
use crate::{AppState, ErrorResponse};
use actix_web::{
    HttpResponse, Responder, Result, error, get,
    http::StatusCode,
    post,
    web::{Data, Json},
};
use serde::{Deserialize, Serialize};
use sqlx::query;
#[derive(Deserialize, Debug)]
struct CreateUser {
    first_name: String,
    last_name: String,
    password: String,
    email: String,
}

#[post("/signup")]
async fn create_account(data: Data<AppState>, user_info: Json<CreateUser>) -> Result<HttpResponse> {
    let record = query!(
        "SELECT password FROM users WHERE email = $1",
        &user_info.email
    )
    .fetch_optional(&data.pool)
    .await
    .map_err(error::ErrorInternalServerError)?;

    if let Some(_) = record {
        return Ok(HttpResponse::BadRequest().json(ErrorResponse {
            message: "email already exists".into(),
            error: "".into(),
        }));
    };

    let password = hash_password(&user_info.password).map_err(error::ErrorInternalServerError)?;

    let record = query!(
        "INSERT INTO users (first_name, last_name, password, email) VALUES ($1, $2, $3, $4)",
        &user_info.first_name,
        &user_info.last_name,
        &password,
        &user_info.email
    )
    .execute(&data.pool)
    .await
    .map_err(error::ErrorInternalServerError)?;
    //dbg!(row.unwrap().password);
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "Account created successfully"})))
}
