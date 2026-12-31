use std::env;
use std::net::SocketAddr;
use std::str::FromStr;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub bind_address: SocketAddr,
}

impl ServerConfig {
    pub fn from_values(host: &str, port: &str) -> Result<Self, String> {
        let address = format!("{host}:{port}");
        let bind_address = SocketAddr::from_str(&address)
            .map_err(|_| format!("invalid APP_HOST/APP_PORT bind address: {address}"))?;
        Ok(Self { bind_address })
    }

    pub fn from_env() -> Result<Self, String> {
        let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
        let port = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_owned());
        Self::from_values(&host, &port)
    }
}
