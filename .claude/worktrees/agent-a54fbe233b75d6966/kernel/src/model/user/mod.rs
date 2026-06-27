// kernel/src/model/user/mod.rs
use crate::model::{
    id::UserId,
    role::Role,
    value_object::{Email, UserName},
};
pub mod command;

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub name: UserName,
    pub email: Email,
    pub role: Role,
}
