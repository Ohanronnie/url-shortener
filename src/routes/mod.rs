use actix_web::{middleware::from_fn, web};
pub mod auth;
pub mod user;

use crate::routes::user::modify_user;
use crate::routes::{auth::signin, user::get_user};
use crate::utils::auth::auth;
use auth::create_account;
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/auth").service(create_account).service(signin))
        .service(web::scope("/users").wrap(from_fn(auth)).service(get_user).service(modify_user));
}
