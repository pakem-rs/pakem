mod app;
mod routes;

use pakem::prelude::*;

//                  PAKEM FRAMEWORK APPLICATION ENTRYPOINT
// High-performance, elegant Rust web backend & API engine.

#[tokio::main]
async fn main() {
    // 1. Load configuration from .env file
    dotenvy::dotenv().ok();

    // 2. Initialize the application engine with Web & API routes
    let app = Application::new()
        .with_web(routes::web::router())
        .with_api(routes::api::router());

    let host = std::env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("APP_PORT").unwrap_or_else(|_| "8000".to_string());
    let bind_addr = format!("{}:{}", host, port);

    println!("⚡ Welcome to Pakem Framework");
    println!("🚀 Server running at http://{}", bind_addr);
    println!("📖 API Endpoints ready at http://{}/api", bind_addr);

    // 3. Launch HTTP server
    app.serve(&bind_addr).await;
}
