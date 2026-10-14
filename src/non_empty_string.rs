use std::fmt::Display;

/// Errors that can occur when manipulating or constructing a [`NonEmptyString`] and [`NonEmptyStringAllowWhitespace`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum NonEmptyStringError {
    /// An operation attempted to create an empty string.
    #[error("empty string")]
    Empty,

    /// An operation attempted to create a whitespace-only string.
    #[error("whitespace only string")]
    WhitespaceOnly,
}

/// A string that is not empty.
///
/// # Type Parameters
/// - `ALLOW_WHITESPACE`: When `true`, allows whitespace-only strings. When `false`, rejects whitespace-only strings.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "String"))]
pub struct NonEmptyStringBase<const ALLOW_WHITESPACE: bool>(String);

/// A non-empty string that rejects whitespace-only input.
pub type NonEmptyString = NonEmptyStringBase<false>;

/// A non-empty string that allows whitespace-only input.
pub type NonEmptyStringAllowWhitespace = NonEmptyStringBase<true>;

impl<const ALLOW_WHITESPACE: bool> AsRef<str> for NonEmptyStringBase<ALLOW_WHITESPACE> {
    #[inline]
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl<const ALLOW_WHITESPACE: bool> Display for NonEmptyStringBase<ALLOW_WHITESPACE> {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl<const ALLOW_WHITESPACE: bool> TryFrom<String> for NonEmptyStringBase<ALLOW_WHITESPACE> {
    type Error = NonEmptyStringError;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl<const ALLOW_WHITESPACE: bool> TryFrom<&str> for NonEmptyStringBase<ALLOW_WHITESPACE> {
    type Error = NonEmptyStringError;

    #[inline]
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl<const ALLOW_WHITESPACE: bool> std::ops::Deref for NonEmptyStringBase<ALLOW_WHITESPACE> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const ALLOW_WHITESPACE: bool> NonEmptyStringBase<ALLOW_WHITESPACE> {
    /// Creates a new [`NonEmptyStringBase`].
    ///
    /// # Errors
    /// - [`NonEmptyStringError::Empty`] when input is empty.
    /// - [`NonEmptyStringError::WhitespaceOnly`] when input is whitespace only and `ALLOW_WHITESPACE` is `false`.
    #[inline]
    pub fn new(value: impl Into<String>) -> Result<Self, NonEmptyStringError> {
        let value = value.into();
        if value.is_empty() {
            Err(NonEmptyStringError::Empty)
        } else if !ALLOW_WHITESPACE && value.trim().is_empty() {
            Err(NonEmptyStringError::WhitespaceOnly)
        } else {
            Ok(Self(value))
        }
    }

    /// Consumes this [`NonEmptyStringBase`] and returns the [`String`] value.
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> String {
        self.0
    }
}

#[cfg(feature = "sqlx")]
mod sqlx_impl {
    use super::*;

    impl<const ALLOW_WHITESPACE: bool, DB> sqlx::Type<DB> for NonEmptyStringBase<ALLOW_WHITESPACE>
    where
        DB: sqlx::Database,
        String: sqlx::Type<DB>,
    {
        #[inline]
        fn type_info() -> DB::TypeInfo {
            String::type_info()
        }

        #[inline]
        fn compatible(type_info: &DB::TypeInfo) -> bool {
            String::compatible(type_info)
        }
    }

    impl<'q, const ALLOW_WHITESPACE: bool, DB> sqlx::Encode<'q, DB> for NonEmptyStringBase<ALLOW_WHITESPACE>
    where
        DB: sqlx::Database,
        String: sqlx::Encode<'q, DB>,
    {
        #[inline]
        fn encode_by_ref(
            &self,
            buffer: &mut <DB as sqlx::Database>::ArgumentBuffer,
        ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
            self.0.encode_by_ref(buffer)
        }

        #[inline]
        fn produces(&self) -> Option<DB::TypeInfo> {
            self.0.produces()
        }

        #[inline]
        fn size_hint(&self) -> usize {
            self.0.size_hint()
        }
    }

    impl<'r, const ALLOW_WHITESPACE: bool, DB> sqlx::Decode<'r, DB> for NonEmptyStringBase<ALLOW_WHITESPACE>
    where
        DB: sqlx::Database,
        String: sqlx::Decode<'r, DB>,
    {
        #[inline]
        fn decode(value: <DB as sqlx::Database>::ValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
            Self::new(String::decode(value)?).map_err(|error| Box::new(error) as _)
        }
    }
}

#[cfg(feature = "sea-orm")]
mod sea_orm_impl {
    use super::*;
    use sea_orm::sea_query::{Nullable, ValueType};
    use sea_orm::{TryGetable, Value};

    impl<const ALLOW_WHITESPACE: bool> From<NonEmptyStringBase<ALLOW_WHITESPACE>> for Value {
        #[inline]
        fn from(value: NonEmptyStringBase<ALLOW_WHITESPACE>) -> Self {
            value.0.into()
        }
    }

    impl<const ALLOW_WHITESPACE: bool> TryGetable for NonEmptyStringBase<ALLOW_WHITESPACE> {
        #[inline]
        fn try_get_by<I: sea_orm::ColIdx>(res: &sea_orm::QueryResult, index: I) -> Result<Self, sea_orm::TryGetError> {
            String::try_get_by(res, index).and_then(|value| {
                <Self as TryFrom<String>>::try_from(value)
                    .map_err(|error| sea_orm::TryGetError::DbErr(sea_orm::DbErr::Type(error.to_string())))
            })
        }
    }

    impl<const ALLOW_WHITESPACE: bool> ValueType for NonEmptyStringBase<ALLOW_WHITESPACE> {
        #[inline]
        fn try_from(value: Value) -> Result<Self, sea_orm::sea_query::ValueTypeErr> {
            <String as ValueType>::try_from(value)
                .and_then(|value| <Self as TryFrom<String>>::try_from(value).map_err(|_| sea_orm::sea_query::ValueTypeErr))
        }

        #[inline]
        fn type_name() -> String {
            std::any::type_name::<Self>().to_owned()
        }

        #[inline]
        fn array_type() -> sea_orm::sea_query::ArrayType {
            String::array_type()
        }

        #[inline]
        fn column_type() -> sea_orm::sea_query::ColumnType {
            String::column_type()
        }
    }

    impl<const ALLOW_WHITESPACE: bool> Nullable for NonEmptyStringBase<ALLOW_WHITESPACE> {
        #[inline]
        fn null() -> Value {
            String::null()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";

        // act
        let result: NonEmptyString = NonEmptyString::new(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_new_empty() {
        // arrange
        let str = "";

        // act
        let result = NonEmptyString::new(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_new_whitespace() {
        // arrange
        let str = "\t \n";

        // act
        let result = NonEmptyString::new(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::WhitespaceOnly));
    }

    #[test]
    fn test_new_allow_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";

        // act
        let result = NonEmptyStringAllowWhitespace::new(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_new_allow_whitespace_empty() {
        // arrange
        let str = "";

        // act
        let result = NonEmptyStringAllowWhitespace::new(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_new_allow_whitespace_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "\t \n";

        // act
        let result = NonEmptyStringAllowWhitespace::new(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_into_inner() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";
        let non_empty: NonEmptyString = NonEmptyString::new(str)?;

        // act
        let result = non_empty.into_inner();

        // assert
        assert_eq!(result, str);
        Ok(())
    }

    #[test]
    fn test_try_from_str() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";

        // act
        let result: NonEmptyString = NonEmptyString::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_try_from_str_empty() {
        // arrange
        let str = "";

        // act
        let result = NonEmptyString::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_try_from_str_whitespace() {
        // arrange
        let str = "\t \n";

        // act
        let result = NonEmptyString::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::WhitespaceOnly));
    }

    #[test]
    fn test_try_from_string() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!".to_owned();

        // act
        let result: NonEmptyString = NonEmptyString::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), "Hello, World!");
        Ok(())
    }

    #[test]
    fn test_try_from_string_empty() {
        // arrange
        let str = String::new();

        // act
        let result = NonEmptyString::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_try_from_string_whitespace() {
        // arrange
        let str = "\t \n".to_owned();

        // act
        let result = NonEmptyString::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::WhitespaceOnly));
    }

    #[test]
    fn test_try_from_str_allow_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_try_from_str_allow_whitespace_empty() {
        // arrange
        let str = "";

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_try_from_str_allow_whitespace_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "\t \n";

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), str);
        Ok(())
    }

    #[test]
    fn test_try_from_string_allow_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!".to_owned();

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), "Hello, World!");
        Ok(())
    }

    #[test]
    fn test_try_from_string_allow_whitespace_empty() {
        // arrange
        let str = String::new();

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str);

        // assert
        assert_eq!(result, Err(NonEmptyStringError::Empty));
    }

    #[test]
    fn test_try_from_string_allow_whitespace_whitespace() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "\t \n".to_owned();

        // act
        let result = NonEmptyStringAllowWhitespace::try_from(str)?;

        // assert
        assert_eq!(result.as_ref(), "\t \n");
        Ok(())
    }

    #[test]
    fn test_deref() -> Result<(), NonEmptyStringError> {
        // arrange
        let str = "Hello, World!";
        let non_empty = NonEmptyString::new(str)?;

        // act
        let result: &str = &non_empty;

        // assert
        assert_eq!(result, str);
        Ok(())
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    #[test]
    fn test_serde_serialize() -> Result<(), Box<dyn std::error::Error>> {
        // arrange
        let str = "Hello, World!";
        let expected = r#""Hello, World!""#;
        let non_empty: NonEmptyString = NonEmptyString::new(str)?;

        // act
        let result = serde_json::to_string(&non_empty)?;

        // assert
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_serde_deserialize() -> Result<(), Box<dyn std::error::Error>> {
        // arrange
        let json = r#""Hello, World!""#;
        let expected = "Hello, World!";

        // act
        let result: NonEmptyString = serde_json::from_str(json)?;

        // assert
        assert_eq!(result.as_ref(), expected);
        Ok(())
    }

    #[test]
    fn test_serde_deserialize_empty() {
        // arrange
        let json = r#""""#;

        // act
        let result = serde_json::from_str::<NonEmptyString>(json);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_serde_deserialize_whitespace() {
        // arrange
        let json = r#""\t \n""#;

        // act
        let result = serde_json::from_str::<NonEmptyString>(json);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_serde_serialize_allow_whitespace() -> Result<(), Box<dyn std::error::Error>> {
        // arrange
        let str = "Hello, World!";
        let expected = r#""Hello, World!""#;
        let non_empty = NonEmptyStringAllowWhitespace::new(str)?;

        // act
        let result = serde_json::to_string(&non_empty)?;

        // assert
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_serde_deserialize_allow_whitespace() -> Result<(), Box<dyn std::error::Error>> {
        // arrange
        let json = r#""Hello, World!""#;
        let expected = "Hello, World!";

        // act
        let result = serde_json::from_str::<NonEmptyStringAllowWhitespace>(json)?;

        // assert
        assert_eq!(result.as_ref(), expected);
        Ok(())
    }

    #[test]
    fn test_serde_deserialize_allow_whitespace_empty() {
        // arrange
        let json = r#""""#;

        // act
        let result = serde_json::from_str::<NonEmptyStringAllowWhitespace>(json);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_serde_deserialize_allow_whitespace_whitespace() -> Result<(), Box<dyn std::error::Error>> {
        // arrange
        let json = r#""\t \n""#;

        // act
        let result = serde_json::from_str::<NonEmptyStringAllowWhitespace>(json)?;

        // assert
        assert_eq!(result.as_ref(), "\t \n");
        Ok(())
    }
}

#[cfg(all(test, feature = "sqlx"))]
mod sqlx_tests {
    use super::*;
    use sqlx::Connection;
    use std::assert_matches;

    #[tokio::test]
    async fn test_sqlx_round_trip_inner_value() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // arrange
        let value = NonEmptyString::new("Hello, World!")?;
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let decoded: NonEmptyString = sqlx::query_scalar("SELECT ?")
            .bind(value.clone())
            .fetch_one(&mut connection)
            .await?;

        // assert
        assert_eq!(decoded, value);
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_decode_empty_string_rejected() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let result = sqlx::query_scalar::<_, NonEmptyString>("SELECT ''")
            .fetch_one(&mut connection)
            .await;

        // assert
        assert_matches!(result, Err(sqlx::Error::ColumnDecode { .. }));
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_decode_whitespace_rejected() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let result = sqlx::query_scalar::<_, NonEmptyString>("SELECT '   '")
            .fetch_one(&mut connection)
            .await;

        // assert
        assert_matches!(result, Err(sqlx::Error::ColumnDecode { .. }));
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_decode_whitespace_allow_whitespace() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let decoded = sqlx::query_scalar::<_, NonEmptyStringAllowWhitespace>("SELECT '   '")
            .fetch_one(&mut connection)
            .await?;

        // assert
        assert_eq!(decoded.as_ref(), "   ");
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_decode_null_as_option() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let decoded = sqlx::query_scalar::<_, Option<NonEmptyString>>("SELECT NULL")
            .fetch_one(&mut connection)
            .await?;

        // assert
        assert_eq!(decoded, None);
        Ok(())
    }
}

#[cfg(all(test, feature = "sea-orm"))]
mod sea_orm_test {
    use super::*;
    use sea_orm::sea_query::{Nullable, ValueType};
    use sea_orm::{ConnectionTrait, Database, DbBackend, Statement, TryGetError, TryGetable, Value};
    use std::assert_matches;

    #[test]
    fn test_value_round_trip_inner_string() -> Result<(), NonEmptyStringError> {
        // arrange
        let value = NonEmptyString::new("Hello, World!")?;

        // act
        let sea_value = Value::from(value.clone());
        let result = <NonEmptyString as ValueType>::try_from(sea_value);

        // assert
        assert_matches!(result, Ok(decoded) if decoded == value);
        Ok(())
    }

    #[test]
    fn test_value_type_rejects_non_string_inner_value() {
        // arrange
        let value = Value::from(0);

        // act
        let result = <NonEmptyString as ValueType>::try_from(value);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_value_type_rejects_empty_inner_string() {
        // arrange
        let value = Value::String(Some(String::new()));

        // act
        let result = <NonEmptyString as ValueType>::try_from(value);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_value_type_rejects_whitespace_only_inner_string() {
        // arrange
        let value = Value::String(Some(" \t\n".to_owned()));

        // act
        let result = <NonEmptyString as ValueType>::try_from(value);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_value_type_allows_whitespace_when_configured() {
        // arrange
        let value = Value::String(Some(" \t\n".to_owned()));

        // act
        let result = <NonEmptyStringAllowWhitespace as ValueType>::try_from(value);

        // assert
        assert_matches!(result, Ok(decoded) if decoded.as_ref() == " \t\n");
    }

    #[test]
    fn test_value_type_metadata_matches_inner_string() {
        // arrange
        let non_empty_array_type = <NonEmptyString as ValueType>::array_type();
        let non_empty_column_type = <NonEmptyString as ValueType>::column_type();
        let whitespace_array_type = <NonEmptyStringAllowWhitespace as ValueType>::array_type();
        let whitespace_column_type = <NonEmptyStringAllowWhitespace as ValueType>::column_type();

        // act
        let inner_array_type = <String as ValueType>::array_type();
        let inner_column_type = <String as ValueType>::column_type();

        // assert
        assert_eq!(non_empty_array_type, inner_array_type);
        assert_eq!(non_empty_column_type, inner_column_type);
        assert_eq!(whitespace_array_type, inner_array_type);
        assert_eq!(whitespace_column_type, inner_column_type);
    }

    #[test]
    fn test_nullable_value_matches_inner_string() {
        // arrange
        let expected = <String as Nullable>::null();

        // act
        let actual = <NonEmptyString as Nullable>::null();

        // assert
        assert_eq!(actual, expected);
    }

    #[tokio::test]
    async fn test_try_getable_round_trip_inner_string() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT 'Hello, World!'");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.as_ref().map(|row| NonEmptyString::try_get_by(row, 0)).transpose()?;

        // assert
        assert_eq!(decoded.as_deref(), Some("Hello, World!"));
        Ok(())
    }

    #[tokio::test]
    async fn test_try_getable_allows_whitespace_when_configured() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT '   '");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row
            .as_ref()
            .map(|row| NonEmptyStringAllowWhitespace::try_get_by(row, 0))
            .transpose()?;

        // assert
        assert_eq!(decoded.as_deref(), Some("   "));
        Ok(())
    }

    #[tokio::test]
    async fn test_try_getable_rejects_empty_inner_string() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT ''");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.map(|row| NonEmptyString::try_get_by(&row, 0));

        // assert
        assert_matches!(decoded, Some(Err(TryGetError::DbErr(_))));
        Ok(())
    }

    #[tokio::test]
    async fn test_try_getable_rejects_whitespace_only_inner_string() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT '   '");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.map(|row| NonEmptyString::try_get_by(&row, 0));

        // assert
        assert_matches!(decoded, Some(Err(TryGetError::DbErr(_))));
        Ok(())
    }

    #[tokio::test]
    async fn test_try_getable_rejects_null_value() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT NULL");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.map(|row| NonEmptyString::try_get_by(&row, 0));

        // assert
        assert_matches!(decoded, Some(Err(TryGetError::Null(_))));
        Ok(())
    }
}
