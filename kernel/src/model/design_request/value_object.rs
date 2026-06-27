use std::fmt;

use shared::error::{AppError, AppResult};

fn non_empty_string(type_name: &str, value: impl Into<String>) -> AppResult<String> {
    let value = value.into();
    if value.trim().is_empty() {
        return Err(AppError::UnprocessableEntity(format!(
            "{type_name} must not be empty"
        )));
    }
    Ok(value)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmployeeId(String);

impl EmployeeId {
    pub fn new(value: impl Into<String>) -> AppResult<Self> {
        Ok(Self(non_empty_string("EmployeeId", value)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for EmployeeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Department(String);

impl Department {
    pub fn new(value: impl Into<String>) -> AppResult<Self> {
        Ok(Self(non_empty_string("Department", value)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for Department {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersonName(String);

impl PersonName {
    pub fn new(value: impl Into<String>) -> AppResult<Self> {
        Ok(Self(non_empty_string("PersonName", value)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for PersonName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhoneExtension(String);

impl PhoneExtension {
    pub fn new(value: impl Into<String>) -> AppResult<Self> {
        Ok(Self(non_empty_string("PhoneExtension", value)?))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Display for PhoneExtension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FileSize(i64);

impl FileSize {
    pub fn new(value: i64) -> AppResult<Self> {
        if value < 0 {
            return Err(AppError::UnprocessableEntity(
                "size_bytes must not be negative".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(self) -> i64 {
        self.0
    }
}
