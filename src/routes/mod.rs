use actix_web::{dev::HttpServiceFactory, middleware::from_fn, web};
pub mod auth;
pub mod user;
use auth::create_account;

use crate::routes::{auth::{auth, signin}, user::get_user};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg
    .service(web::scope("/auth").service(create_account).service(signin))
    .service(web::scope("/users").wrap(from_fn(auth)).service(get_user))
    ;
}
