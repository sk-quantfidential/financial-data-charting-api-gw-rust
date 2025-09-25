use axum::http::StatusCode;
use charting_api_gw::infrastructure::web::create_app;
use hyper::{Request, Body};
use tower::ServiceExt;

#[tokio::test]
async fn test_market_data_endpoints_return_not_found_initially() {
    // Red phase: These endpoints don't exist yet, should return 404
    let app = create_app();

    let endpoints = vec![
        "/api/v1/market-data/candles",
        "/api/v1/market-data/l1",
        "/api/v1/market-data/l2",
        "/api/v1/instruments/search",
    ];

    for endpoint in endpoints {
        let request = Request::builder()
            .uri(endpoint)
            .method("GET")
            .body(Body::empty())
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "Endpoint {} should return 404 initially",
            endpoint
        );
    }
}

#[tokio::test]
async fn test_cors_headers_configured() {
    // Red phase: CORS middleware not configured yet
    let app = create_app();

    let request = Request::builder()
        .uri("/health")
        .method("OPTIONS")
        .header("Origin", "http://localhost:3000")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    // Should have CORS headers for frontend integration
    assert!(response.headers().contains_key("access-control-allow-origin"));
}