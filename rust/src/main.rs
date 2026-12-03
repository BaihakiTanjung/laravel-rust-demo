use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

async fn health() -> Json<Value> {
    Json(json!({"status": "ok", "lang": "rust", "ver": env!("CARGO_PKG_VERSION")}))
}

async fn info() -> Json<Value> {
    Json(json!({
        "app": "laravel-rust-demo",
        "runtime": "rust",
        "arch": std::env::consts::ARCH,
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(info)).route("/healthz", get(health));
    let l = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("rust-service listening on 8080");
    axum::serve(l, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_semver_like() {
        let v = env!("CARGO_PKG_VERSION");
        assert!(v.contains('.'), "version must be semver-ish, got {v}");
    }

    #[tokio::test]
    async fn health_payload_shape() {
        let r = super::health().await;
        assert_eq!(r.0["status"], "ok");
        assert_eq!(r.0["lang"], "rust");
    }
}
