mod error;
mod handlers;
mod models;
mod routes;
mod state;

#[tokio::main]
async fn main() {
    let app_state = state::AppState::new();
    let app = routes::app(app_state);

    let tcp_listener = tokio::net::TcpListener::bind("0.0.0.0:1234").await.unwrap();
    println!("tcp listener on port 1234");

    axum::serve(tcp_listener, app).await.unwrap();
}
