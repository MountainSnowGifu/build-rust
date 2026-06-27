use serde::{Deserialize, Serialize};
use shared::error::AppError;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(into = "String")]
pub struct UserId(uuid::Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
    pub fn raw(self) -> uuid::Uuid {
        self.0
    }
}
impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}
impl FromStr for UserId {
    type Err = AppError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(uuid::Uuid::parse_str(s)?))
    }
}
impl From<uuid::Uuid> for UserId {
    fn from(u: uuid::Uuid) -> Self {
        Self(u)
    }
}
impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.0
                .as_simple()
                .encode_lower(&mut uuid::Uuid::encode_buffer())
        )
    }
}
impl From<UserId> for String {
    fn from(id: UserId) -> Self {
        id.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(into = "String")]
pub struct DesignRequestId(uuid::Uuid);

impl DesignRequestId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
    pub fn raw(self) -> uuid::Uuid {
        self.0
    }
}
impl Default for DesignRequestId {
    fn default() -> Self {
        Self::new()
    }
}
impl FromStr for DesignRequestId {
    type Err = AppError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(uuid::Uuid::parse_str(s)?))
    }
}
impl From<uuid::Uuid> for DesignRequestId {
    fn from(u: uuid::Uuid) -> Self {
        Self(u)
    }
}
impl std::fmt::Display for DesignRequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.0
                .as_simple()
                .encode_lower(&mut uuid::Uuid::encode_buffer())
        )
    }
}
impl From<DesignRequestId> for String {
    fn from(id: DesignRequestId) -> Self {
        id.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(into = "String")]
pub struct DeliverableId(uuid::Uuid);

impl DeliverableId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
    pub fn raw(self) -> uuid::Uuid {
        self.0
    }
}
impl Default for DeliverableId {
    fn default() -> Self {
        Self::new()
    }
}
impl FromStr for DeliverableId {
    type Err = AppError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(uuid::Uuid::parse_str(s)?))
    }
}
impl From<uuid::Uuid> for DeliverableId {
    fn from(u: uuid::Uuid) -> Self {
        Self(u)
    }
}
impl std::fmt::Display for DeliverableId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.0
                .as_simple()
                .encode_lower(&mut uuid::Uuid::encode_buffer())
        )
    }
}
impl From<DeliverableId> for String {
    fn from(id: DeliverableId) -> Self {
        id.to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(into = "String")]
pub struct FileId(uuid::Uuid);

impl FileId {
    pub fn new() -> Self {
        Self(uuid::Uuid::new_v4())
    }
    pub fn raw(self) -> uuid::Uuid {
        self.0
    }
}
impl Default for FileId {
    fn default() -> Self {
        Self::new()
    }
}
impl FromStr for FileId {
    type Err = AppError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(uuid::Uuid::parse_str(s)?))
    }
}
impl From<uuid::Uuid> for FileId {
    fn from(u: uuid::Uuid) -> Self {
        Self(u)
    }
}
impl std::fmt::Display for FileId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.0
                .as_simple()
                .encode_lower(&mut uuid::Uuid::encode_buffer())
        )
    }
}
impl From<FileId> for String {
    fn from(id: FileId) -> Self {
        id.to_string()
    }
}
