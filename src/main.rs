mod config;
mod routes;

use actix_web::{web, App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let config = config::ServerConfig::from_env()
        .map_err(|message| std::io::Error::new(std::io::ErrorKind::InvalidInput, message))?;
    println!("Starting rust-backend on {}", config.bind_address);

    HttpServer::new(|| App::new().route("/health", web::get().to(routes::health)))
        .bind(config.bind_address)?
        .run()
        .await
}
