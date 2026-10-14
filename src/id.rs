use std::cmp::Ordering;
use std::fmt::Debug;
use std::fmt::Display;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;

/// A strongly typed identifier wrapper bound to a specific entity type.
/// Use this to prevent accidental mixing of IDs between different entity types (e.g. mixing `UserId` and `ProductId`).
pub struct Id<T, K> {
    value: K,
    _marker: PhantomData<fn() -> T>,
}

impl<T, K: Debug> Debug for Id<T, K> {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(&self.value, f)
    }
}

impl<T, K: Display> Display for Id<T, K> {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.value, f)
    }
}

impl<T, K: Default> Default for Id<T, K> {
    #[inline]
    fn default() -> Self {
        Self::new(K::default())
    }
}

impl<T, K: Copy> Copy for Id<T, K> {}
impl<T, K: Clone> Clone for Id<T, K> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T, K: Eq> Eq for Id<T, K> {}
impl<T, K: PartialEq> PartialEq for Id<T, K> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.value.eq(&other.value)
    }
}

impl<T, K: PartialOrd> PartialOrd for Id<T, K> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl<T, K: Ord> Ord for Id<T, K> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.value.cmp(&other.value)
    }
}

impl<T, K: Hash> Hash for Id<T, K> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl<T, K> From<K> for Id<T, K> {
    #[inline]
    fn from(value: K) -> Self {
        Self::new(value)
    }
}

impl<T, K> AsRef<K> for Id<T, K> {
    #[inline]
    fn as_ref(&self) -> &K {
        &self.value
    }
}

impl<T, K> Id<T, K> {
    /// Creates a new strongly typed identifier.
    #[inline]
    #[must_use]
    pub const fn new(value: K) -> Self {
        Self {
            value,
            _marker: PhantomData,
        }
    }

    /// Consumes the identifier, returning its underlying value.
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> K {
        self.value
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    impl<T, K: Serialize> Serialize for Id<T, K> {
        #[inline]
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            self.value.serialize(serializer)
        }
    }

    impl<'de, T, K: Deserialize<'de>> Deserialize<'de> for Id<T, K> {
        #[inline]
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            K::deserialize(deserializer).map(Self::new)
        }
    }
}

#[cfg(feature = "sqlx")]
mod sqlx_impl {
    use super::*;

    impl<T, K, DB> sqlx::Type<DB> for Id<T, K>
    where
        DB: sqlx::Database,
        K: sqlx::Type<DB>,
    {
        #[inline]
        fn type_info() -> DB::TypeInfo {
            K::type_info()
        }

        #[inline]
        fn compatible(type_info: &DB::TypeInfo) -> bool {
            K::compatible(type_info)
        }
    }

    impl<'q, T, K, DB> sqlx::Encode<'q, DB> for Id<T, K>
    where
        DB: sqlx::Database,
        K: sqlx::Encode<'q, DB>,
    {
        #[inline]
        fn encode_by_ref(
            &self,
            buffer: &mut <DB as sqlx::Database>::ArgumentBuffer,
        ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
            self.value.encode_by_ref(buffer)
        }

        #[inline]
        fn produces(&self) -> Option<DB::TypeInfo> {
            self.value.produces()
        }

        #[inline]
        fn size_hint(&self) -> usize {
            self.value.size_hint()
        }
    }

    impl<'r, T, K, DB> sqlx::Decode<'r, DB> for Id<T, K>
    where
        DB: sqlx::Database,
        K: sqlx::Decode<'r, DB>,
    {
        #[inline]
        fn decode(value: <DB as sqlx::Database>::ValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
            K::decode(value).map(Self::new)
        }
    }
}

#[cfg(feature = "sea-orm")]
mod sea_orm_impl {
    use super::*;
    use sea_orm::sea_query::{Nullable, ValueType};
    use sea_orm::{TryGetable, Value};

    impl<T, K> From<Id<T, K>> for Value
    where
        K: Into<Self>,
    {
        #[inline]
        fn from(id: Id<T, K>) -> Self {
            id.value.into()
        }
    }

    impl<T, K> TryGetable for Id<T, K>
    where
        K: TryGetable,
    {
        #[inline]
        fn try_get_by<I: sea_orm::ColIdx>(res: &sea_orm::QueryResult, index: I) -> Result<Self, sea_orm::TryGetError> {
            K::try_get_by(res, index).map(Self::new)
        }
    }

    impl<T, K> ValueType for Id<T, K>
    where
        K: ValueType,
    {
        #[inline]
        fn try_from(value: Value) -> Result<Self, sea_orm::sea_query::ValueTypeErr> {
            K::try_from(value).map(Self::new)
        }

        #[inline]
        fn type_name() -> String {
            std::any::type_name::<Self>().to_owned()
        }

        #[inline]
        fn array_type() -> sea_orm::sea_query::ArrayType {
            K::array_type()
        }

        #[inline]
        fn column_type() -> sea_orm::sea_query::ColumnType {
            K::column_type()
        }
    }

    impl<T, K> Nullable for Id<T, K>
    where
        K: Nullable,
    {
        #[inline]
        fn null() -> Value {
            K::null()
        }
    }
}

#[cfg(feature = "uuid")]
mod uuid_impl {
    use super::*;
    use uuid::Uuid;

    impl<T> Id<T, Uuid> {
        /// Creates a new identifier with a random version 4 UUID.
        #[inline]
        #[must_use]
        pub fn new_v4() -> Self {
            Self::new(Uuid::new_v4())
        }

        /// Creates a new identifier with a random version 7 UUID.
        #[inline]
        #[must_use]
        pub fn now_v7() -> Self {
            Self::new(Uuid::now_v7())
        }

        /// Creates a new identifier with a nil UUID.
        #[inline]
        #[must_use]
        pub const fn nil() -> Self {
            Self::new(Uuid::nil())
        }

        /// Creates a new identifier from a string representation.
        #[inline]
        pub fn parse_str(value: &str) -> Result<Self, uuid::Error> {
            Uuid::parse_str(value).map(Self::new)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clone() {
        // arrange
        let id = Id::<(), String>::new(String::from("id"));

        // act
        let clone = id.clone();

        // assert
        assert_eq!(id, clone);
    }

    #[test]
    fn test_eq() {
        // arrange
        let id1 = Id::<(), String>::new(String::from("id"));
        let id2 = Id::<(), String>::new(String::from("id"));
        let id3 = Id::<(), String>::new(String::from("different_id"));

        // assert
        assert_eq!(id1, id2);
        assert_eq!(id1, id1);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_cmp() {
        // arrange
        let id1 = Id::<(), i32>::new(1);
        let id2 = Id::<(), i32>::new(2);
        let id3 = Id::<(), i32>::new(3);
        let id4 = Id::<(), i32>::new(3);

        // assert
        assert!(id1 < id2);
        assert!(id2 >= id1);
        assert!(id2 < id3);
        assert!(id3 >= id2);
        assert!(id3 <= id4);
        assert!(id3 >= id4);
    }

    #[test]
    fn test_partial_cmp() {
        // arrange
        let id1 = Id::<(), i32>::new(1);
        let id2 = Id::<(), i32>::new(2);
        let id3 = Id::<(), i32>::new(1);

        // assert
        assert_eq!(id1.partial_cmp(&id2), Some(Ordering::Less));
        assert_eq!(id2.partial_cmp(&id1), Some(Ordering::Greater));
        assert_eq!(id1.partial_cmp(&id3), Some(Ordering::Equal));
    }

    #[test]
    fn test_partial_cmp_nan() {
        // arrange
        let id_num = Id::<(), f32>::new(1.0f32);
        let id_nan = Id::<(), f32>::new(f32::NAN);

        // assert
        assert_eq!(id_num.partial_cmp(&id_nan), None);
        assert_eq!(id_nan.partial_cmp(&id_num), None);
        assert_eq!(id_nan.partial_cmp(&id_nan), None);
    }

    #[test]
    fn test_from() {
        // arrange
        let expected = "id_123";

        // act
        let id: Id<(), String> = Id::from(String::from(expected));

        // assert
        assert_eq!(id.as_ref(), expected);
    }

    #[test]
    fn test_into_inner() {
        // arrange
        let expected = String::from("id_123");
        let id = Id::<(), String>::new(expected.clone());

        // act
        let result = id.into_inner();

        // assert
        assert_eq!(result, expected);
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    #[test]
    fn test_serialize() -> Result<(), serde_json::Error> {
        // arrange
        let num = 42;
        let id = Id::<(), i64>::new(num);

        // act
        let json = serde_json::to_string(&id)?;

        // assert
        assert_eq!(json, num.to_string());
        Ok(())
    }

    #[test]
    fn test_deserialize() -> Result<(), serde_json::Error> {
        // arrange
        let num = 42;

        // act
        let result = serde_json::from_str::<Id<(), i32>>(&num.to_string())?;

        // assert
        assert_eq!(result.into_inner(), num);
        Ok(())
    }
}

#[cfg(all(test, feature = "sqlx"))]
mod sqlx_tests {
    use super::*;
    use sqlx::Connection;

    #[tokio::test]
    async fn test_sqlx_round_trip_inner_value() -> Result<(), sqlx::Error> {
        // arrange
        let id = Id::<(), i64>::new(i64::MIN);
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let decoded: Id<(), i64> = sqlx::query_scalar("SELECT ?").bind(id).fetch_one(&mut connection).await?;

        // assert
        assert_eq!(decoded, id);
        Ok(())
    }
}

#[cfg(all(test, feature = "uuid"))]
mod uuid_tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_new_v4() {
        // act
        let id = Id::<(), Uuid>::new_v4();

        // assert
        assert_eq!(id.into_inner().get_version(), Some(uuid::Version::Random));
        assert_ne!(id.into_inner(), Uuid::nil());
    }

    #[test]
    fn test_now_v7() {
        // act
        let id = Id::<(), Uuid>::now_v7();

        // assert
        assert_eq!(id.into_inner().get_version(), Some(uuid::Version::SortRand));
        assert_ne!(id.into_inner(), Uuid::nil());
    }

    #[test]
    fn test_nil() {
        // act
        let id = Id::<(), Uuid>::nil();

        // assert
        assert_eq!(id.into_inner(), Uuid::nil());
    }

    #[test]
    fn test_parse_str_valid() -> Result<(), uuid::Error> {
        // arrange
        let uuid_str = "550e8400-e29b-41d4-a716-446655440000";
        let expected = Uuid::parse_str(uuid_str)?;

        // act
        let id = Id::<(), Uuid>::parse_str(uuid_str)?;

        // assert
        assert_eq!(id.into_inner(), expected);
        Ok(())
    }

    #[test]
    fn test_parse_str_nil() -> Result<(), uuid::Error> {
        // arrange
        let uuid_str = "00000000-0000-0000-0000-000000000000";

        // act
        let id = Id::<(), Uuid>::parse_str(uuid_str)?;

        // assert
        assert_eq!(id.into_inner(), Uuid::nil());
        Ok(())
    }

    #[test]
    fn test_parse_str_uppercase() -> Result<(), uuid::Error> {
        // arrange
        let uuid_str = "550E8400-E29B-41D4-A716-446655440000";
        let expected = Uuid::parse_str(uuid_str)?;

        // act
        let id = Id::<(), Uuid>::parse_str(uuid_str)?;

        // assert
        assert_eq!(id.into_inner(), expected);
        Ok(())
    }

    #[test]
    fn test_parse_str_invalid_format() {
        // arrange
        let invalid_str = "not-a-uuid";

        // act
        let result = Id::<(), Uuid>::parse_str(invalid_str);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_str_empty() {
        // arrange
        let empty_str = "";

        // act
        let result = Id::<(), Uuid>::parse_str(empty_str);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_str_wrong_length() {
        // arrange
        let short_str = "550e8400-e29b-41d4-a716";

        // act
        let result = Id::<(), Uuid>::parse_str(short_str);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_str_missing_hyphens() -> Result<(), uuid::Error> {
        // arrange
        let no_hyphens = "550e8400e29b41d4a716446655440000";
        let expected = Uuid::parse_str(no_hyphens)?;

        // act
        let id = Id::<(), Uuid>::parse_str(no_hyphens)?;

        // assert
        assert_eq!(id.into_inner(), expected);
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
    fn test_value_round_trip() {
        // arrange
        let id = Id::<(), i64>::new(i64::MIN);

        // act
        let value = Value::from(id);
        let result = <Id<(), i64> as ValueType>::try_from(value);

        // assert
        assert_matches!(result, Ok(decoded) if decoded == id);
    }

    #[test]
    fn test_value_type_rejects_mismatched_inner_value() {
        // arrange
        let value = Value::from(String::from("not an integer"));

        // act
        let result = <Id<(), i64> as ValueType>::try_from(value);

        // assert
        assert!(result.is_err());
    }

    #[test]
    fn test_value_type_metadata_matches_inner_type() {
        // arrange
        let id_type = <Id<(), i64> as ValueType>::array_type();
        let id_column = <Id<(), i64> as ValueType>::column_type();

        // act
        let inner_type = <i64 as ValueType>::array_type();
        let inner_column = <i64 as ValueType>::column_type();

        // assert
        assert_eq!(id_type, inner_type);
        assert_eq!(id_column, inner_column);
    }

    #[test]
    fn test_nullable_value_matches_inner_type() {
        // arrange
        let expected = <i64 as Nullable>::null();

        // act
        let actual = <Id<(), i64> as Nullable>::null();

        // assert
        assert_eq!(actual, expected);
    }

    #[tokio::test]
    async fn test_try_getable_round_trip_inner_value() -> Result<(), sea_orm::DbErr> {
        // arrange
        let id = Id::<(), i64>::new(i64::MIN);
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_sql_and_values(DbBackend::Sqlite, "SELECT ?", [id.into()]);

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.as_ref().map(|row| Id::<(), i64>::try_get_by(row, 0)).transpose()?;

        // assert
        assert_eq!(decoded, Some(id));
        Ok(())
    }

    #[tokio::test]
    async fn test_try_getable_rejects_null_value() -> Result<(), sea_orm::DbErr> {
        // arrange
        let connection = Database::connect("sqlite::memory:").await?;
        let statement = Statement::from_string(DbBackend::Sqlite, "SELECT NULL");

        // act
        let row = connection.query_one_raw(statement).await?;
        let decoded = row.map(|row| Id::<(), i64>::try_get_by(&row, 0));

        // assert
        assert_matches!(decoded, Some(Err(TryGetError::Null(_))));
        Ok(())
    }
}
