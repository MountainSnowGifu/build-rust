use super::{
    auth::build_auth_routers, design_request::build_design_request_routers,
    design_worker::build_design_worker_routers, file::build_file_routers,
    health::build_health_check_routers, user::build_user_router,
};
use axum::Router;
use registry::AppRegistry;

pub fn routes() -> Router<AppRegistry> {
    let router = Router::new()
        .merge(build_health_check_routers())
        .merge(build_auth_routers())
        .merge(build_user_router())
        .merge(build_design_request_routers())
        .merge(build_design_worker_routers())
        .merge(build_file_routers());
    Router::new().nest("/api/v1", router)
}
