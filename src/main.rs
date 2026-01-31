use axum::{
    Router,
    extract::State,
    routing::{get, post},
};
use copypasta::{ClipboardContext, ClipboardProvider};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::net::UnixListener;

fn socket_path() -> PathBuf {
    let mut runtime_dir = match dirs::runtime_dir() {
        Some(dir) => dir,
        _ => dirs::home_dir().unwrap_or_else(|| "/tmp".into()),
    };
    runtime_dir.push("remotework.sock");
    runtime_dir
}

#[derive(Clone)]
struct AppState {
    clipboard: Arc<Mutex<ClipboardContext>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            clipboard: Arc::new(Mutex::new(ClipboardContext::new().unwrap())),
        }
    }

    fn clipboard(&self) -> String {
        self.clipboard
            .lock()
            .unwrap()
            .get_contents()
            .unwrap_or_default()
    }

    fn set_clipboard(&self, contents: String) -> () {
        let mut board = self.clipboard.lock().unwrap();
        board.set_contents(contents).ok();
    }

    fn open(&self, uri: String) -> () {
        if uri.starts_with("http:") || uri.starts_with("https:") {
            open::that(uri).ok();
        }
    }
}

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = Router::new()
        .route("/clipboard", get(get_clipbaord))
        .route("/clipboard", post(post_clipbaord))
        .route("/open", post(post_open))
        .with_state(state);

    let path = socket_path();
    let _ = tokio::fs::remove_file(&path).await;
    tokio::fs::create_dir_all(path.parent().unwrap())
        .await
        .unwrap();

    let listener = UnixListener::bind(path.clone()).unwrap();
    println!("listening on {}", path.display());
    axum::serve(listener, app).await.unwrap();
}

async fn get_clipbaord(State(state): State<AppState>) -> String {
    state.clipboard()
}

async fn post_clipbaord(State(state): State<AppState>, body: String) -> () {
    state.set_clipboard(body);
}

async fn post_open(State(state): State<AppState>, body: String) -> () {
    state.open(body);
}
