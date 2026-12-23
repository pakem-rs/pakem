mod app;
mod routes;

use pakem::prelude::*;

//                  PAKEM FRAMEWORK APPLICATION ENTRYPOINT
// High-performance, elegant Rust web backend & API engine.

#[tokio::main]
async fn main() {
    #[cfg(feature = "manifest")]
    {
        let args: Vec<String> = std::env::args().collect();
        if args.iter().any(|a| a == "--manifest") {
            let is_md = args.iter().any(|a| a == "--md");
            let pretty = args.iter().any(|a| a == "--pretty");
            let out = args
                .windows(2)
                .find(|w| w[0] == "--out")
                .map(|w| w[1].as_str())
                .unwrap_or(if is_md {
                    "pakem-manifest.md"
                } else {
                    "pakem-manifest.json"
                });
            let path = if is_md {
                pakem::manifest::export_manifest_markdown(".", out)
            } else {
                pakem::manifest::export_manifest_json(".", out, pretty)
            }
            .expect("Gagal mengekspor pakem manifest");
            println!("✅ Manifest diekspor ke {}", path.display());
            return;
        }
    }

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
