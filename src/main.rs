mod lib;
use tower_http::cors::CorsLayer;
use tower::ServiceBuilder;
use axum::{
    routing::{get, post, put, delete},
    Router,
};
// binding the components 
use tokio::net::TcpListener;
use tracing_subscriber;

mod models;
mod error;
mod db;
mod handlers;

use handlers::*;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // initialize tracing (the strings)
    tracing_subscriber::fmt::init();

    // load environment variables from .env file
    dotenv::dotenv().ok();

    // get database URL from environment
    let database_url = std::env::var("DATABASE_URL")
        .expect("the data base url must be in the .env file");

    // initialize database pool
    let pool = db::init_db(&database_url)
        .await
        .expect("Failed to initialize database");

    // build the router with all routes
    let cors = CorsLayer::permissive();
    
    let app = Router::new()
        .route("/tasks", get(list_tasks))
        .route("/tasks", post(create_task))
        .route("/tasks/{id}", get(get_task))
        .route("/tasks/{id}", put(update_task))
        .route("/tasks/{id}", delete(delete_task))
        .with_state(pool)
        .layer(ServiceBuilder::new().layer(cors));

    // create TCP listener on localhost:3001
    let listener = TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind to port 3001");

    println!(" Server running on http://0.0.0.0:3001");

    // start the server
    axum::serve(listener, app)
        .await
        .expect("Server error");
}
