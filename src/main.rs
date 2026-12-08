mod cli;
mod store;

use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::Router;
use serde::Deserialize;
use tower_http::services::ServeDir;

fn start_server() -> Result<(), String> {
    #[derive(Deserialize)]
    struct V {
        #[serde(default)]
        url: Option<String>,
    }

    let app = Router::new()
        .route(
            "/shorten",
            post(|body: String| async move {
                let mut values = serde_json::Deserializer::from_str(&body).into_iter::<V>();
                let url = match values.next() {
                    Some(Ok(v)) => v.url.unwrap_or_default(),
                    _ => {
                        return (
                            StatusCode::BAD_REQUEST,
                            [
                                (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
                                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                            ],
                            "bad json\n",
                        )
                            .into_response();
                    }
                };

                let body = format!(
                    "{}\n",
                    serde_json::to_string(&serde_json::json!({ "url": url })).unwrap()
                );
                ([(header::CONTENT_TYPE, "application/json")], body).into_response()
            }),
        )
        .fallback_service(ServeDir::new("Page"));

    println!("Listening on :8080");

    tokio::runtime::Runtime::new()
        .map_err(|e| e.to_string())?
        .block_on(async {
            let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
                .await
                .map_err(|e| e.to_string())?;
            axum::serve(listener, app).await.map_err(|e| e.to_string())
        })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        if let Err(e) = cli::parse_cli(&args[1..]) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    } else {
        println!("No commands given.");
        println!("Run --help, -h for more info.");
    }
}
