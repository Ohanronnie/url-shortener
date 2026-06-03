use actix_web::{dev::HttpServiceFactory, web};
pub mod auth;

use auth::create_account;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/auth").service(create_account));
}
