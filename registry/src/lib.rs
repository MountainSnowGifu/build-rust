use std::sync::Arc;

use adapter::repository::auth::AuthRepositoryImpl;
use adapter::repository::design_request::DesignRequestRepositoryImpl;
use adapter::repository::design_worker::DesignWorkerRepositoryImpl;
use adapter::repository::file::FileRepositoryImpl;
use adapter::repository::user::UserRepositoryImpl;
use adapter::{database::ConnectionPool, repository::health::HealthCheckRepositoryImpl};
use application::auth::AuthUseCase;
use application::design_request::DesignRequestUseCase;
use application::design_worker::DesignWorkerUseCase;
use application::file::FileUseCase;
use application::user::UserUseCase;
use kernel::repository::auth::AuthRepository;
use kernel::repository::design_request::DesignRequestRepository;
use kernel::repository::design_worker::DesignWorkerRepository;
use kernel::repository::file::FileRepository;
use kernel::repository::health::HealthCheckRepository;
use kernel::repository::user::UserRepository;
use shared::config::{AuthConfig, NginxConfig};

#[derive(Clone)]
pub struct AppRegistryImpl {
    health_check_repository: Arc<dyn HealthCheckRepository>,
    user_repository: Arc<dyn UserRepository>,
    design_request_repository: Arc<dyn DesignRequestRepository>,
    design_worker_repository: Arc<dyn DesignWorkerRepository>,
    file_repository: Arc<dyn FileRepository>,
    auth_repository: Arc<dyn AuthRepository>,
    design_request_usecase: Arc<DesignRequestUseCase>,
    file_usecase: Arc<FileUseCase>,
    user_usecase: Arc<UserUseCase>,
    design_worker_usecase: Arc<DesignWorkerUseCase>,
    auth_usecase: Arc<AuthUseCase>,
    nginx_accel_redirect_base: Option<String>,
}

impl AppRegistryImpl {
    pub fn new(pool: ConnectionPool, auth_config: AuthConfig, nginx_config: Option<NginxConfig>) -> Self {
        let health_check_repository = Arc::new(HealthCheckRepositoryImpl::new(pool.clone()));
        let user_repository = Arc::new(UserRepositoryImpl::new(pool.clone()));
        let design_request_repository = Arc::new(DesignRequestRepositoryImpl::new(pool.clone()));
        let design_worker_repository = Arc::new(DesignWorkerRepositoryImpl::new(pool.clone()));
        let file_repository = Arc::new(FileRepositoryImpl::new());
        let auth_repository = Arc::new(AuthRepositoryImpl::new(pool.clone()));
        let design_request_usecase = Arc::new(DesignRequestUseCase::new(
            design_request_repository.clone(),
            design_worker_repository.clone(),
            file_repository.clone(),
        ));
        let file_usecase = Arc::new(FileUseCase::new(file_repository.clone()));
        let user_usecase = Arc::new(UserUseCase::new(user_repository.clone()));
        let design_worker_usecase =
            Arc::new(DesignWorkerUseCase::new(design_worker_repository.clone()));
        let auth_usecase = Arc::new(AuthUseCase::new(
            auth_repository.clone(),
            auth_config.jwt_secret,
            auth_config.token_ttl_seconds,
        ));

        Self {
            health_check_repository,
            user_repository,
            design_request_repository,
            design_worker_repository,
            file_repository,
            auth_repository,
            design_request_usecase,
            file_usecase,
            user_usecase,
            design_worker_usecase,
            auth_usecase,
            nginx_accel_redirect_base: nginx_config.map(|c| c.accel_redirect_base),
        }
    }

    pub fn health_check_repository(&self) -> Arc<dyn HealthCheckRepository> {
        self.health_check_repository.clone()
    }

    pub fn user_repository(&self) -> Arc<dyn UserRepository> {
        self.user_repository.clone()
    }

    pub fn design_request_repository(&self) -> Arc<dyn DesignRequestRepository> {
        self.design_request_repository.clone()
    }

    pub fn design_worker_repository(&self) -> Arc<dyn DesignWorkerRepository> {
        self.design_worker_repository.clone()
    }

    pub fn design_request_usecase(&self) -> Arc<DesignRequestUseCase> {
        self.design_request_usecase.clone()
    }

    pub fn file_repository(&self) -> Arc<dyn FileRepository> {
        self.file_repository.clone()
    }

    pub fn file_usecase(&self) -> Arc<FileUseCase> {
        self.file_usecase.clone()
    }

    pub fn user_usecase(&self) -> Arc<UserUseCase> {
        self.user_usecase.clone()
    }

    pub fn design_worker_usecase(&self) -> Arc<DesignWorkerUseCase> {
        self.design_worker_usecase.clone()
    }

    pub fn auth_repository(&self) -> Arc<dyn AuthRepository> {
        self.auth_repository.clone()
    }

    pub fn auth_usecase(&self) -> Arc<AuthUseCase> {
        self.auth_usecase.clone()
    }

    pub fn nginx_accel_redirect_base(&self) -> Option<String> {
        self.nginx_accel_redirect_base.clone()
    }
}

#[mockall::automock]
pub trait AppRegistryExt {
    fn health_check_repository(&self) -> Arc<dyn HealthCheckRepository>;
    fn user_repository(&self) -> Arc<dyn UserRepository>;
    fn design_request_repository(&self) -> Arc<dyn DesignRequestRepository>;
    fn design_worker_repository(&self) -> Arc<dyn DesignWorkerRepository>;
    fn file_repository(&self) -> Arc<dyn FileRepository>;
    fn auth_repository(&self) -> Arc<dyn AuthRepository>;
    fn design_request_usecase(&self) -> Arc<DesignRequestUseCase>;
    fn file_usecase(&self) -> Arc<FileUseCase>;
    fn user_usecase(&self) -> Arc<UserUseCase>;
    fn design_worker_usecase(&self) -> Arc<DesignWorkerUseCase>;
    fn auth_usecase(&self) -> Arc<AuthUseCase>;
    fn nginx_accel_redirect_base(&self) -> Option<String>;
}

impl AppRegistryExt for AppRegistryImpl {
    fn health_check_repository(&self) -> Arc<dyn HealthCheckRepository> {
        self.health_check_repository.clone()
    }

    fn user_repository(&self) -> Arc<dyn UserRepository> {
        self.user_repository.clone()
    }

    fn design_request_repository(&self) -> Arc<dyn DesignRequestRepository> {
        self.design_request_repository.clone()
    }

    fn design_worker_repository(&self) -> Arc<dyn DesignWorkerRepository> {
        self.design_worker_repository.clone()
    }

    fn design_request_usecase(&self) -> Arc<DesignRequestUseCase> {
        self.design_request_usecase.clone()
    }

    fn file_repository(&self) -> Arc<dyn FileRepository> {
        self.file_repository.clone()
    }

    fn file_usecase(&self) -> Arc<FileUseCase> {
        self.file_usecase.clone()
    }

    fn user_usecase(&self) -> Arc<UserUseCase> {
        self.user_usecase.clone()
    }

    fn design_worker_usecase(&self) -> Arc<DesignWorkerUseCase> {
        self.design_worker_usecase.clone()
    }

    fn auth_repository(&self) -> Arc<dyn AuthRepository> {
        self.auth_repository.clone()
    }

    fn auth_usecase(&self) -> Arc<AuthUseCase> {
        self.auth_usecase.clone()
    }

    fn nginx_accel_redirect_base(&self) -> Option<String> {
        self.nginx_accel_redirect_base.clone()
    }
}

pub type AppRegistry = Arc<dyn AppRegistryExt + Send + Sync + 'static>;
