use crate::utils::jwt::verify_jwt;
use actix_web::{
    FromRequest, HttpMessage, HttpResponse, Result,
    body::BoxBody,
    dev::{ServiceRequest, ServiceResponse},
    error::{ErrorBadRequest, ErrorUnauthorized},
    middleware::Next,
};
use std::future::{Ready, ready};

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: i32,
}
impl FromRequest for AuthUser {
    type Error = actix_web::Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(
        req: &actix_web::HttpRequest,
        _payload: &mut actix_web::dev::Payload,
    ) -> Self::Future {
        let user = req.extensions().get::<Self>().cloned();
        match user {
            Some(user) => ready(Ok(user)),
            None => ready(Err(ErrorUnauthorized(map_error_to_json("Unauthorized")))),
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
        return Err(ErrorUnauthorized(map_error_to_json(
            "Invalid authorization",
        )));
    } else if token.is_none() {
        return Err(ErrorUnauthorized(map_error_to_json(
            "Invalid authorization",
        )));
    } else if *_type.unwrap() != "Bearer" {
        return Err(ErrorUnauthorized(map_error_to_json(
            "Invalid authorization",
        )));
    }
    let token = *token.unwrap();
    let claims = verify_jwt(token).map_err(|_| {
        ErrorUnauthorized(serde_json::json!({"message": "Invalid or expired token"}))
    })?;

    return Ok(AuthUser {
        user_id: claims.sub.parse().unwrap(),
    });
}

pub async fn auth(req: ServiceRequest, next: Next<BoxBody>) -> Result<ServiceResponse<BoxBody>> {
    let token = req.headers().get("authorization");
    if token.is_none() {
        return Ok(req.into_response(
            HttpResponse::Unauthorized().json(serde_json::json!({"message": "Missing token"})),
        ));
    }
    let user = auth_guard(token.unwrap().to_str().map_err(ErrorBadRequest)?)?;
    req.extensions_mut().insert(user);
    next.call(req).await
}
