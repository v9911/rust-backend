mod routes;

use actix_web::{web, App, HttpServer};
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = env::var("APP_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(8080);

    let bind_address = format!("{host}:{port}");
    println!("Starting rust-backend on {bind_address}");

    HttpServer::new(|| App::new().route("/health", web::get().to(routes::health)))
        .bind(bind_address)?
        .run()
        .await
}
