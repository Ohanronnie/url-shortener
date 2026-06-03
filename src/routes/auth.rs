use std::future::{Ready, ready};

use crate::utils::jwt::{create_jwt, verify_jwt};
use crate::utils::password::{self, hash_password, verify_password};
use crate::{AppState, ErrorResponse};
use actix_web::{FromRequest, HttpMessage};
use actix_web::body::BoxBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::error::{ErrorBadRequest, ErrorInternalServerError, ErrorUnauthorized};
use actix_web::http::header::USER_AGENT;
use actix_web::middleware::Next;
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




#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: String,
}
impl  FromRequest for AuthUser {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &actix_web::HttpRequest, payload: &mut actix_web::dev::Payload) -> Self::Future {
        let user = req.extensions().get::<AuthUser>().cloned();
        match user {
            Some(user) => ready(Ok(user)),
            None => ready(Err(ErrorUnauthorized("Unauthorized")))
        }
    }
}
pub fn map_error_to_json(error: &str) -> serde_json::Value {
    serde_json::json!({"message": error })
}
fn auth_guard(authorization: &str) -> actix_web::Result<AuthUser> {
    let token: Vec<&str> = authorization.split(" ").collect();
    let (_type, token) = (token.get(0), token.get(1));

    if _type.is_none() {
        return Err(ErrorUnauthorized(map_error_to_json("Invalid authorization")));
    } else if token.is_none() {
        return Err(ErrorUnauthorized(map_error_to_json("Invalid authorization")));
    } else if *_type.unwrap() != "Bearer" {
        return Err(ErrorUnauthorized(map_error_to_json("Invalid authorization")));
    }
    let token = *token.unwrap();
    let claims = verify_jwt(token).map_err(ErrorUnauthorized)?;

    return Ok(AuthUser {
        user_id: claims.sub,
    });
}

pub async fn auth(req: ServiceRequest, next: Next<BoxBody>) -> Result<ServiceResponse<BoxBody>> {
    let token = req.headers().get("authorization");
    if token.is_none() {
        return Ok(req.into_response(HttpResponse::Unauthorized().json(serde_json::json!({"message": "Missing token"}))));
    }
    let user = auth_guard(token.unwrap().to_str().map_err(ErrorBadRequest)?)?;
    req.extensions_mut().insert(user);
    next.call(req).await
}