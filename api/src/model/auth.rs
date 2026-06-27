use garde::Validate;
use kernel::model::auth::{AccessToken, command::Login};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    #[garde(email)]
    pub email: String,
    #[garde(length(min = 1))]
    pub password: String,
}

impl From<LoginRequest> for Login {
    fn from(value: LoginRequest) -> Self {
        let LoginRequest { email, password } = value;
        Self { email, password }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

impl From<AccessToken> for LoginResponse {
    fn from(value: AccessToken) -> Self {
        let AccessToken {
            access_token,
            token_type,
            expires_in,
        } = value;
        Self {
            access_token,
            token_type,
            expires_in,
        }
    }
}
