#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("bind 127.0.0.1:8080");
    println!("property-service listening on http://127.0.0.1:8080");
    axum::serve(listener, property_service::router())
        .await
        .expect("server error");
}
