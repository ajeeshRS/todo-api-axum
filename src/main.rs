use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Todo {
    id: u32,
    title: String,
    tick: bool,
}



#[derive(Debug, Deserialize)]
struct CreateTodoRequest {
    title: String,
}

#[derive(Clone)]
struct AppState {
    todos: Arc<Mutex<Vec<Todo>>>,
    next_id: Arc<Mutex<u32>>,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        todos: Arc::new(Mutex::new(Vec::new())),
        next_id: Arc::new(Mutex::new(1)),
    };

    let app = Router::new()
        .route("/", get(get_todos))
        .route("/create", post(create_todo))
        .route("/delete/{id}", delete(delete_todo))
        .route("/tick/{id}", post(tick_todo))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}


async fn get_todos(State(state): State<AppState>) -> impl IntoResponse {
    let todos = state.todos.lock().await;

    Json(todos.clone())
}

async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodoRequest>,
) -> impl IntoResponse {
    let mut todos = state.todos.lock().await;

    let mut next_id = state.next_id.lock().await;

    let new_todo = Todo {
        id: *next_id,
        title: payload.title,
        tick: false,
    };

    *next_id += 1;

    todos.push(new_todo.clone());

    (StatusCode::CREATED, Json(new_todo))
}

async fn tick_todo(State(state): State<AppState>, Path(id): Path<u32>) -> impl IntoResponse {
    let mut todos = state.todos.lock().await;

    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        todo.tick = !todo.tick;
        (StatusCode::OK, Json(todo.clone()))
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(Todo {
                id: 0,
                title: "Not found".to_string(),
                tick: false,
            }),
        )
    }
}

async fn delete_todo(State(state): State<AppState>, Path(id): Path<u32>) -> impl IntoResponse {
    let mut todos = state.todos.lock().await;

    if let Some(pos) = todos.iter().position(|t| t.id == id) {
        let deleted_todo = todos.remove(pos);
        (StatusCode::OK, Json(deleted_todo))
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(Todo {
                id: 0,
                title: "Not found".to_string(),
                tick: false,
            }),
        )
    }
}
