use axum::{Router, extract, response, routing};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", routing::get(get))
        .route("/", routing::post(post))
        .route("/anon", routing::get(|| async { "Hello axum!" }));
    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get() -> String {
    String::from("Hello axum!")
}

async fn post(extract::Json(payload): extract::Json<PostData>) -> response::Json<PostData> {
    let res = PostData {
        name: payload.name,
        age: payload.age,
    };
    response::Json(res)
}

#[derive(Serialize, Deserialize)]
struct PostData {
    name: String,
    age: i32,
}
