use actix_web::{HttpResponse, Result, get};


use crate::routes::auth::AuthUser;


#[get("/")]
pub async fn get_user(user: AuthUser) -> Result<HttpResponse> {
	dbg!(user);
	Ok(HttpResponse::Ok().body("body"))
}
