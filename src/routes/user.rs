use actix_web::{
    HttpResponse, Result, 
    error::{ ErrorInternalServerError},
    get, patch,
    web::{self, Json},
};
use serde::Deserialize;
use sqlx::query;

use crate::{
    AppState,
    utils::{
        auth::AuthUser,
        password::{hash_password, verify_password},
    },
};

#[get("/")]
pub async fn get_user(user: AuthUser, state: web::Data<AppState>) -> Result<HttpResponse> {
    let user_id = user
        .user_id;
    let record = query!(
        "SELECT id, first_name, last_name, email FROM users WHERE id = $1",
        &user_id
    )
    .fetch_one(&state.pool)
    .await
    .map_err(ErrorInternalServerError)?;

    let response_json = serde_json::json!({"first_name": record.first_name, "last_name": record.last_name, "email": record.email, "id": record.id });
    Ok(HttpResponse::Ok().json(response_json))
}

#[derive(Deserialize)]
struct PatchUser {
    first_name: Option<String>,
    last_name: Option<String>,
    old_password: Option<String>,
    new_password: Option<String>,
}

#[patch("/")]
pub async fn modify_user(
    user: AuthUser,
    state: web::Data<AppState>,
    body: Json<PatchUser>,
) -> Result<HttpResponse> {
    let user_id = user
        .user_id;
    let body = body.into_inner();
    let mut password: Option<String> = None;

    if body.first_name.is_none()
        && body.last_name.is_none()
        && body.old_password.is_none()
        && body.new_password.is_none()
    {
        return Ok(HttpResponse::Ok().json(serde_json::json!({})));
    };

    if body.new_password.is_none() {
        if !body.old_password.is_none() {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"message": "New password not provided."})));
        }
    } else if !body.new_password.is_none() {
        if body.old_password.is_none() {
            return Ok(HttpResponse::BadRequest()
                .json(serde_json::json!({"message": "Old password not provided."})));
        }
    }

    if body.new_password.is_some() && body.old_password.is_some() {
        let old_password = body.old_password.as_ref().unwrap();
        let new_password = body.new_password.as_ref().unwrap();
        let record = query!("SELECT password FROM users WHERE id = $1", user_id)
            .fetch_one(&state.pool)
            .await
            .map_err(ErrorInternalServerError)?;
        let password_match =
            verify_password(old_password, &record.password).map_err(ErrorInternalServerError)?;
        if !password_match {
            return Ok(
                HttpResponse::Ok().json(serde_json::json!({"message": "Incorrect password"}))
            );
        }
        password = Some(hash_password(new_password).map_err(ErrorInternalServerError)?);
    }

    let record = query!(
        r#"
		UPDATE users 
		SET 
			first_name = COALESCE($1, first_name),
			last_name = COALESCE($2, last_name),
			password = COALESCE($3, password)
		WHERE id = $4
		RETURNING id, first_name, last_name
		"#,
        body.first_name,
        body.last_name,
        password,
        user_id
    )
    .fetch_one(&state.pool)
    .await
    .map_err(ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "message": "Success",
        "data": {
            "first_name":record.first_name,
            "last_name": record.last_name
        }
    })))
}
