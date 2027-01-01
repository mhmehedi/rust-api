use axum::{response::Html, routing::get, Json, Router};
use serde::Serialize;

#[derive(Serialize)]
struct Delivery {
    id: u32,
    area: &'static str,
    status: &'static str,
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

const DELIVERIES: [Delivery; 3] = [
    Delivery { id: 1, area: "Dhanmondi", status: "delivered" },
    Delivery { id: 2, area: "Uttara", status: "on the way" },
    Delivery { id: 3, area: "Mirpur", status: "packed" },
];

async fn home() -> Html<&'static str> {
    Html(include_str!("home.html"))
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn deliveries() -> Json<&'static [Delivery]> {
    Json(&DELIVERIES)
}

#[cfg(unix)]
async fn stop_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    let mut term = signal(SignalKind::terminate()).expect("SIGTERM handler");
    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/deliveries", get(deliveries));

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("could not open the port");
    println!("Listening on {port}");

    axum::serve(listener, app)
        .with_graceful_shutdown(stop_signal())
        .await
        .expect("server error");
}
