use axum::Router;
use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
    routing::post,
};
use serde::Deserialize;
use tower_http::services::ServeDir;

#[derive(Deserialize)]
struct ShortenRequest {
    #[serde(default)]
    url: Option<String>,
}

pub fn create_router() -> Router {
    Router::new()
        .route(
            "/shorten",
            post(|body: String| async move {
                let mut values =
                    serde_json::Deserializer::from_str(&body).into_iter::<ShortenRequest>();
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
        .fallback_service(ServeDir::new("Page"))
}
