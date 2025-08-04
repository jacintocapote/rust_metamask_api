use axum::{routing::*, Router, Json, extract::State};
use std::net::SocketAddr;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use mongodb::{Client, options::ClientOptions, Collection, bson::{doc, Document}};
use std::sync::Arc;
use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
struct AppState {
    users: Collection<Document>,
}

#[derive(Deserialize)]
struct CreateUser {
    address: String,
    signature: String,
}

#[derive(Serialize)]
struct UserResponse {
    id: String,
    address: String,
}

async fn create_user(State(state): State<Arc<AppState>>, Json(payload): Json<CreateUser>) -> Json<UserResponse> {
    let id = Uuid::new_v4().to_string();
    let user_doc = doc! {
        "id": &id,
        "address": &payload.address,
        "signature": &payload.signature,
    };

    state.users.insert_one(user_doc, None).await.unwrap();

    Json(UserResponse {
        id,
        address: payload.address,
    })
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let mongo_uri = env::var("MONGODB_URI").expect("MONGODB_URI must be set");
    let client = Client::with_uri_str(&mongo_uri).await.unwrap();
    let db = client.database("metamask_app");
    let users = db.collection::<Document>("users");

    let state = Arc::new(AppState { users });

    let app = Router::new()
        .route("/users", post(create_user))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Listening on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}