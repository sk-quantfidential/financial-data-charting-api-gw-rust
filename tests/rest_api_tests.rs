use axum::http::StatusCode;
use charting_api_gw::infrastructure::web::create_app;
use axum::body::Body;
use axum::http::Request;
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
async fn test_cors_headers_configured_for_health_endpoint() {
    // Test CORS configuration on health endpoint
    let app = create_app();

    let request = Request::builder()
        .uri("/health")
        .method("GET")
        .header("Origin", "http://localhost:3000")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    // Should have CORS headers for frontend integration
    assert!(response.headers().contains_key("access-control-allow-origin"));
    assert_eq!(
        response.headers().get("access-control-allow-origin").unwrap(),
        "*"
    );
}

#[tokio::test]
async fn test_cors_preflight_request() {
    // Test CORS preflight (OPTIONS) request
    let app = create_app();

    let request = Request::builder()
        .uri("/health")
        .method("OPTIONS")
        .header("Origin", "http://localhost:3000")
        .header("Access-Control-Request-Method", "GET")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().contains_key("access-control-allow-origin"));
    assert!(response.headers().contains_key("access-control-allow-methods"));
}

#[tokio::test]
async fn test_api_versioning_structure() {
    // Test that our API follows versioning best practices
    let app = create_app();

    let versioned_endpoints = vec![
        "/api/v1/market-data/candles",
        "/api/v1/market-data/l1",
        "/api/v1/market-data/l2",
        "/api/v1/instruments/search",
        "/api/v1/analytics/risk",
    ];

    for endpoint in versioned_endpoints {
        let request = Request::builder()
            .uri(endpoint)
            .method("GET")
            .body(Body::empty())
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();

        // Red phase: Should return 404 since endpoints aren't implemented
        // But the routing structure should be consistent
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}

#[tokio::test]
async fn test_invalid_routes_return_404() {
    // Test that invalid routes return proper 404
    let app = create_app();

    let invalid_routes = vec![
        "/nonexistent",
        "/api/v2/future-version",
        "/api/v1/typo-endpoint",
        "/health/extra/path",
    ];

    for route in invalid_routes {
        let request = Request::builder()
            .uri(route)
            .method("GET")
            .body(Body::empty())
            .unwrap();

        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "Route {} should return 404",
            route
        );
    }
}