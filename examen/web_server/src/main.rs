use axum::{Router, routing::get};
#[tokio::main]
async fn main() {
    // Definimos las rutas
    let app = Router::new().route("/", get(inicio));
    // Arrancamos el servidor
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
// Handler
async fn inicio() -> &'static str {
    "Servidor de Andrés Moros"
}
