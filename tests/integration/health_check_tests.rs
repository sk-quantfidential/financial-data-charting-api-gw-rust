use axum::http::StatusCode;
use charting_api_gw::infrastructure::web::create_app;
use hyper::{body::to_bytes, Request, Body};
use tower::ServiceExt;

#[tokio::test]
async fn test_server_starts_and_responds_to_health() {
    // Red phase: This test should fail initially as health endpoint doesn't exist
    let app = create_app();

    let request = Request::builder()
        .uri("/health")
        .method("GET")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body()).await.unwrap();
    let body_str = std::str::from_utf8(&body).unwrap();

    assert!(body_str.contains("healthy"));
}