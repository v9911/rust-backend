use actix_web::{test, web, App};
use rust_backend::routes;

#[actix_rt::test]
async fn health_returns_ok_and_service_identity() {
    let app = test::init_service(App::new().route("/health", web::get().to(routes::health))).await;
    let request = test::TestRequest::get().uri("/health").to_request();
    let response = test::call_and_read_body(&app, request).await;
    let body: serde_json::Value = serde_json::from_slice(&response).expect("valid JSON");
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "rust-backend");
}
