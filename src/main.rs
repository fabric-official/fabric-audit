
use axum::{routing::get, Router, response::IntoResponse};
use axum::extract::ws::{WebSocketUpgrade, Message};
use axum::response::Response;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/healthz", get(health))
        .route("/", get(root))
        .route("/ws", get(ws_handler));

    let addr = SocketAddr::from(([0,0,0,0], 8080));
    println!("listening on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}

async fn health() -> impl IntoResponse { axum::Json(serde_json::json!({"status":"ok"})) }
async fn root() -> impl IntoResponse { axum::Json(serde_json::json!({"service":"audit-ws"})) }
async fn ws_handler(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(|mut socket| async move {
        let msg = serde_json::json!({"type":"heartbeat","ts":format!("{}", chrono::Utc::now())}).to_string();
        let _ = socket.send(Message::Text(msg)).await;
    })
}
