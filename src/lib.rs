pub mod app;
pub mod routes;

use pakem::prelude::*;

/// Entrypoint router untuk Pakem Desktop Engine (`canting desktop:run`).
pub async fn create_router_and_serve(
    listener: tokio::net::TcpListener,
) -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let app = Application::new()
        .with_web(routes::web::router())
        .with_api(routes::api::router());

    app.serve_listener(listener).await;
    Ok(())
}
