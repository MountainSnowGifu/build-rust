use axum::{Router, routing::post};
use registry::AppRegistry;

use crate::handler::file::upload_file;

pub fn build_file_routers() -> Router<AppRegistry> {
    let files_router = Router::new().route("/", post(upload_file));

    Router::new().nest("/files", files_router)
}
