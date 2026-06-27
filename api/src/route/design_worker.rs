use axum::{Router, routing::get};
use registry::AppRegistry;

use crate::handler::design_worker::list_design_workers;

pub fn build_design_worker_routers() -> Router<AppRegistry> {
    let design_workers_router = Router::new().route("/", get(list_design_workers));

    Router::new().nest("/design-workers", design_workers_router)
}
