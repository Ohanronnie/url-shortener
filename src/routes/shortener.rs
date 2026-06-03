use crate::{
    AppState,
    utils::auth::{AuthUser, map_error_to_json},
};
use actix_web::{
    HttpResponse, Result, error::ErrorInternalServerError, get, post, web::{Data, Json, Path}
};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sqlx::query;
use url::Url;

#[derive(Deserialize)]
struct ShortenLink {
    link: String,
}

fn random_string(len: usize) -> String {
    let chars = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();

    (0..len)
        .map(|_| {
            let index = rng.random_range(0..chars.len());
            chars[index] as char
        })
        .collect()
}

#[post("/new")]
pub async fn shortener(
    user: AuthUser,
    body: Json<ShortenLink>,
    state: Data<AppState>,
) -> Result<HttpResponse> {
    let url = Url::parse(&body.link);
    if let Err(_) = url {
        return Ok(HttpResponse::BadRequest().json(map_error_to_json("Invalid url provided.")));
    }
    let url = url.unwrap().to_string();
    let user_id = user.user_id;
    let random_str = random_string(10);

    let record = query!(
        "INSERT INTO urlmappings (id, url, user_id) VALUES ($1, $2, $3) RETURNING id, url",
        &random_str,
        &url,
        &user_id
    )
    .fetch_one(&state.pool)
    .await
    .map_err(ErrorInternalServerError)?;

    Ok(
        HttpResponse::Ok().json(serde_json::json!({"message": "success", "data": {
            "id": record.id,
            "url": record.url
        }})),
    )
}


#[get("/{id}")]
async fn get_url(state: Data<AppState>, params: Path<String>) -> Result<HttpResponse> {
	let id = params.into_inner();
	let record = query!("SELECT url FROM urlmappings WHERE id = $1", id).fetch_one(&state.pool).await;
	match record {
		Err(error) => {
			return Ok(HttpResponse::NotFound().json(map_error_to_json("Not found.")))
		},
		Ok(record) => {
			return Ok(HttpResponse::Found().append_header(("Location", record.url)).finish())
		}
	}
}