use std::sync::Arc;

use kernel::{
    model::{
        role::Role,
        user::User,
        value_object::{Email, UserName},
    },
    repository::user::MockUserRepository,
};
use registry::MockAppRegistryExt;
use rstest::fixture;

#[fixture]
pub fn fixture_registry() -> MockAppRegistryExt {
    MockAppRegistryExt::new()
}

#[fixture]
pub fn fixture(mut fixture_registry: MockAppRegistryExt) -> MockAppRegistryExt {
    fixture_registry.expect_user_repository().returning(|| {
        let mut mock_user_repository = MockUserRepository::new();
        mock_user_repository
            .expect_find_current_user()
            .returning(|id| {
                Ok(Some(User {
                    id,
                    name: UserName::new("dummy-user").unwrap(),
                    email: Email::new("dummy@example.com").unwrap(),
                    role: Role::User,
                }))
            });
        Arc::new(mock_user_repository)
    });
    fixture_registry
}

// to_bytesなどを使って関数やトレイトに切り出してしまってもよいのだが、
// ライフタイムの解決がうまくいかないケースがある。そのため、マクロとして
// 生成させた方が楽なため、マクロを使用している。
#[macro_export]
macro_rules! deserialize_json {
    ($res:expr, $target:ty) => {{
        use tokio_stream::StreamExt;

        let mut bytes = Vec::new();
        let body = $res.into_body();
        let mut stream = body.into_data_stream();
        while let Ok(Some(chunk)) = stream.try_next().await {
            bytes.extend_from_slice(&chunk[..]);
        }
        let body: $target = serde_json::from_slice(&bytes)?;
        body
    }};
}
