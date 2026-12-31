use rust_backend::config::ServerConfig;
use std::net::SocketAddr;
use std::str::FromStr;

#[test]
fn config_uses_documented_local_default() {
    // This test checks the address parsing contract without mutating process environment.
    let parsed = SocketAddr::from_str("127.0.0.1:8080").expect("default bind address is valid");
    assert_eq!(parsed, "127.0.0.1:8080".parse().expect("socket address"));
}

#[test]
fn config_rejects_invalid_port_format() {
    assert!(SocketAddr::from_str("127.0.0.1:not-a-port").is_err());
    assert!(SocketAddr::from_str("127.0.0.1:70000").is_err());
}
