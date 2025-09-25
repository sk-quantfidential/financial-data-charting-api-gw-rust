use charting_api_gw::infrastructure::web::create_app;
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting Charting API Gateway");

    // Create the axum app
    let app = create_app();

    // Create a TCP listener
    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    info!("Listening on http://0.0.0.0:3000");

    // Start the server
    axum::serve(listener, app).await?;

    Ok(())
}
