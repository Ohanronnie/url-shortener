use crate::utils::jwt::{create_jwt};
use crate::utils::password::{ hash_password, verify_password};
use crate::{AppState, ErrorResponse};


use actix_web::error::{ErrorInternalServerError};

use actix_web::{
    HttpResponse, Result, error, 
    post,
    web::{Data, Json},
};

use serde::{Deserialize};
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
        "INSERT INTO users (first_name, last_name, password, email) VALUES ($1, $2, $3, $4) RETURNING id",
        &user_info.first_name,
        &user_info.last_name,
        &password,
        &user_info.email
    )
    .fetch_one(&data.pool)
    .await
    .map_err(error::ErrorInternalServerError)?;
    //dbg!(row.unwrap().password);

    let jwt_token = create_jwt(record.id.to_string()).map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(
        serde_json::json!({ "message": "Account created successfully", "auth_token": jwt_token }),
    ))
}

#[derive(Debug, Deserialize)]
struct LoginUser {
    email: String,
    password: String,
}

#[post("/signin")]
async fn signin(data: Data<AppState>, user_info: Json<LoginUser>) -> Result<HttpResponse> {
    let record = query!(
        "SELECT password, id FROM users WHERE email = $1",
        &user_info.email
    )
    .fetch_one(&data.pool)
    .await;
    if let Err(_) = record {
        return Ok(
            HttpResponse::BadRequest().json(serde_json::json!({ "message": "Invalid details" }))
        );
    }

    let record = record.unwrap();
    let password =
        verify_password(&user_info.password, &record.password).map_err(ErrorInternalServerError)?;
    if !password {
        return Ok(
            HttpResponse::BadRequest().json(serde_json::json!({ "message": "Invalid details" }))
        );
    }

    let jwt_token = create_jwt(record.id.to_string()).map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({"message": "Success", "auth_token": jwt_token})))
}
