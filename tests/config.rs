use rust_backend::config::ServerConfig;

#[test]
fn config_accepts_valid_host_and_port() {
    let config = ServerConfig::from_values("127.0.0.1", "8080").expect("valid bind config");
    assert_eq!(config.bind_address.to_string(), "127.0.0.1:8080");
}

#[test]
fn config_rejects_invalid_port_and_host() {
    assert!(ServerConfig::from_values("127.0.0.1", "not-a-port").is_err());
    assert!(ServerConfig::from_values("invalid host", "8080").is_err());
    assert!(ServerConfig::from_values("127.0.0.1", "70000").is_err());
}
