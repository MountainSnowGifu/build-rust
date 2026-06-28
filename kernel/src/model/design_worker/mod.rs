use std::fmt;

use strum::{AsRefStr, EnumString};

use crate::model::design_request::value_object::{Department, EmployeeId, PersonName};
use shared::error::{AppError, AppResult};

/// 設計担当者の一意な識別子 (DesignWorker 集約の ID)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DesignWorkerId(String);

impl DesignWorkerId {
    pub fn new(value: impl Into<String>) -> AppResult<Self> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(AppError::UnprocessableEntity(
                "DesignWorkerId must not be empty".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for DesignWorkerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 設計担当者のロール
#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString)]
pub enum DesignWorkerRole {
    #[strum(serialize = "DESIGN_WORKER")]
    DesignWorker,
    #[strum(serialize = "LEAD_DESIGNER")]
    LeadDesigner,
    #[strum(serialize = "SENIOR_DESIGNER")]
    SeniorDesigner,
}

impl fmt::Display for DesignWorkerRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

/// 担当者の稼働状態
#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString)]
pub enum WorkerAvailability {
    #[strum(serialize = "AVAILABLE")]
    Available,
    #[strum(serialize = "BUSY")]
    Busy,
    #[strum(serialize = "UNAVAILABLE")]
    Unavailable,
}

impl fmt::Display for WorkerAvailability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

#[derive(Debug)]
pub struct DesignWorker {
    pub user_id: DesignWorkerId,
    pub employee_id: EmployeeId,
    pub name: PersonName,
    pub department: Department,
    pub role: DesignWorkerRole,
    pub active: bool,
    pub availability: WorkerAvailability,
    pub assigned_request_count: i64,
    pub skills: Vec<String>,
}
