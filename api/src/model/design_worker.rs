use kernel::model::design_worker::DesignWorker;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignWorkersResponse {
    pub items: Vec<DesignWorkerResponse>,
    pub total: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignWorkerResponse {
    pub user_id: String,
    pub employee_id: String,
    pub name: String,
    pub department: String,
    pub role: String,
    pub active: bool,
    pub availability: String,
    pub assigned_request_count: i64,
    pub skills: Vec<String>,
}

impl From<DesignWorker> for DesignWorkerResponse {
    fn from(value: DesignWorker) -> Self {
        let DesignWorker {
            user_id,
            employee_id,
            name,
            department,
            role,
            active,
            availability,
            assigned_request_count,
            skills,
        } = value;
        Self {
            user_id: user_id.into_inner(),
            employee_id: employee_id.into_inner(),
            name: name.into_inner(),
            department: department.into_inner(),
            role: role.to_string(),
            active,
            availability: availability.to_string(),
            assigned_request_count,
            skills,
        }
    }
}
