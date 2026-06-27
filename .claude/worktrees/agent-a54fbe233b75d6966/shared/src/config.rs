use anyhow::Result;

pub struct AppConfig {
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub nginx: Option<NginxConfig>,
}

impl AppConfig {
    pub fn new() -> Result<Self> {
        let database = DatabaseConfig {
            path: std::env::var("DATABASE_PATH")?,
        };

        let token_ttl_seconds = match std::env::var("JWT_TOKEN_TTL_SECONDS") {
            Ok(v) => v.parse()?,
            Err(std::env::VarError::NotPresent) => 3600,
            Err(e) => return Err(e.into()),
        };

        let auth = AuthConfig {
            jwt_secret: std::env::var("JWT_SECRET")?,
            token_ttl_seconds,
        };

        // NGINX_ACCEL_REDIRECT_BASE が設定されている場合、X-Accel-Redirect を使用する
        // 例: NGINX_ACCEL_REDIRECT_BASE=/internal-files
        let nginx = std::env::var("NGINX_ACCEL_REDIRECT_BASE")
            .ok()
            .map(|base| NginxConfig { accel_redirect_base: base });

        Ok(Self { database, auth, nginx })
    }
}

pub struct DatabaseConfig {
    pub path: String,
}

pub struct AuthConfig {
    pub jwt_secret: String,
    pub token_ttl_seconds: i64,
}

pub struct NginxConfig {
    /// X-Accel-Redirect で使用する NGINX 内部ロケーションのプレフィックス
    /// 例: "/internal-files"
    pub accel_redirect_base: String,
}
