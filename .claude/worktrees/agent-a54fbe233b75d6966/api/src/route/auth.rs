use crate::handler::auth::{login, logout};
use axum::{Router, routing::post};
use registry::AppRegistry;

pub fn build_auth_routers() -> Router<AppRegistry> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
}
