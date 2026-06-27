/// SQLite上でドメインのID型(UserId/DesignRequestId/DeliverableId等)をTEXTカラムとして
/// やり取りするための、アダプタ層専用のラッパー。
///
/// ドメイン層(kernel)のID型はDB技術を知るべきではないため、`sqlx::Type`/`Encode`/`Decode`
/// の実装はここに置き、クエリの境界でドメイン型との変換を行う。
pub(crate) struct SqliteUuid(pub uuid::Uuid);

impl sqlx::Type<sqlx::Sqlite> for SqliteUuid {
    fn type_info() -> sqlx::sqlite::SqliteTypeInfo {
        <String as sqlx::Type<sqlx::Sqlite>>::type_info()
    }
}

impl<'q> sqlx::Encode<'q, sqlx::Sqlite> for SqliteUuid {
    fn encode_by_ref(
        &self,
        buf: &mut Vec<sqlx::sqlite::SqliteArgumentValue<'q>>,
    ) -> sqlx::encode::IsNull {
        <String as sqlx::Encode<'q, sqlx::Sqlite>>::encode(self.0.to_string(), buf)
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Sqlite> for SqliteUuid {
    fn decode(value: sqlx::sqlite::SqliteValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<'r, sqlx::Sqlite>>::decode(value)?;
        Ok(Self(uuid::Uuid::parse_str(&s)?))
    }
}
