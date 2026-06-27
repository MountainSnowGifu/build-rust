use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};
use registry::AppRegistry;

use crate::handler::design_request::{
    cancel_design_request, delete_deliverable, delete_design_request, download_attachment,
    download_deliverable, list_design_requests, register_design_request, show_design_request,
    update_assignee, update_work, upload_deliverable,
};

pub fn build_design_request_routers() -> Router<AppRegistry> {
    let design_requests_router = Router::new()
        .route("/", get(list_design_requests).post(register_design_request))
        .route(
            "/:design_request_id",
            get(show_design_request).delete(delete_design_request),
        )
        .route("/:design_request_id/assignee", put(update_assignee))
        .route("/:design_request_id/work", patch(update_work))
        .route("/:design_request_id/cancel", post(cancel_design_request))
        .route(
            "/:design_request_id/attachments/:file_id",
            get(download_attachment),
        )
        .route("/:design_request_id/deliverables", post(upload_deliverable))
        .route(
            "/:design_request_id/deliverables/:deliverable_id",
            delete(delete_deliverable),
        )
        .route(
            "/:design_request_id/deliverables/:deliverable_id/download",
            get(download_deliverable),
        );

    Router::new().nest("/design-requests", design_requests_router)
}
