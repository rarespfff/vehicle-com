//! VHAL-style property service: will expose get/set/subscribe on vehicle
//! properties over WebSockets. For now it only serves `GET /health`.

use axum::{routing::get, Router};

/// Builds the HTTP router.
pub fn router() -> Router {
    Router::new().route("/health", get(health))
}

async fn health() -> &'static str {
    "ok"
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn health_returns_ok() {
        assert_eq!(super::health().await, "ok");
    }
}
