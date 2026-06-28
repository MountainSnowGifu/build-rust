use std::str::FromStr;

use kernel::model::design_request::value_object::{Department, EmployeeId, PersonName};
use kernel::model::design_worker::{DesignWorker, DesignWorkerId, DesignWorkerRole, WorkerAvailability};
use shared::error::{AppError, AppResult};

#[derive(sqlx::FromRow)]
pub struct DesignWorkerRow {
    pub user_id: String,
    pub employee_id: String,
    pub name: String,
    pub department: String,
    pub role: String,
    pub active: bool,
    pub availability: String,
    pub assigned_request_count: i64,
}

impl DesignWorkerRow {
    pub fn into_design_worker(self, skills: Vec<String>) -> AppResult<DesignWorker> {
        let DesignWorkerRow {
            user_id,
            employee_id,
            name,
            department,
            role,
            active,
            availability,
            assigned_request_count,
        } = self;

        let availability = WorkerAvailability::from_str(&availability)
            .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;
        let role = DesignWorkerRole::from_str(&role)
            .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;

        Ok(DesignWorker {
            user_id: DesignWorkerId::new(user_id)?,
            employee_id: EmployeeId::new(employee_id)?,
            name: PersonName::new(name)?,
            department: Department::new(department)?,
            role,
            active,
            availability,
            assigned_request_count,
            skills,
        })
    }
}
