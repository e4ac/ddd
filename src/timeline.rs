/// Errors that can occur when manipulating or constructing a [`Timeline`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TimelineError {
    /// An operation attempted to set `updated_at` that predates `created_at`.
    #[error("updated_at cannot be before created_at")]
    InvalidSequence,
}

/// A tracker representing the lifecycle dates of a single entity.
/// Enforces the invariant that `updated_at >= created_at`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Timeline<T> {
    created_at: T,
    updated_at: T,
}

impl<T: Clone> From<T> for Timeline<T> {
    #[inline]
    fn from(value: T) -> Self {
        Self {
            created_at: value.clone(),
            updated_at: value,
        }
    }
}

impl<T: Ord> Timeline<T> {
    /// Creates a new [`Timeline`] container.
    ///
    /// # Errors
    /// [`TimelineError::InvalidSequence`] when `updated_at < created_at`.
    #[inline]
    pub fn new(created_at: T, updated_at: T) -> Result<Self, TimelineError> {
        if updated_at < created_at {
            Err(TimelineError::InvalidSequence)
        } else {
            Ok(Self { created_at, updated_at })
        }
    }

    /// Updates the `updated_at` to a new value.
    ///
    /// # Errors
    /// [`TimelineError::InvalidSequence`] when `time < created_at`.
    #[inline]
    pub fn update(&mut self, time: T) -> Result<(), TimelineError> {
        if time < self.created_at {
            Err(TimelineError::InvalidSequence)
        } else {
            self.updated_at = time;
            Ok(())
        }
    }

    /// Checks if the timeline has been modified (`updated_at > created_at`).
    #[inline]
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.updated_at > self.created_at
    }

    /// Returns the `created_at` value.
    #[inline]
    #[must_use]
    pub const fn created_at(&self) -> &T {
        &self.created_at
    }

    /// Returns the `updated_at` value.
    #[inline]
    #[must_use]
    pub const fn updated_at(&self) -> &T {
        &self.updated_at
    }
}

impl<T: Clone> Timeline<T> {
    /// Resets `updated_at` to match `created_at`.
    #[inline]
    pub fn reset(&mut self) {
        self.updated_at = self.created_at.clone();
    }
}

#[cfg(feature = "chrono")]
mod chrono_impl {
    use super::*;
    use chrono::{DateTime, Utc};

    impl Timeline<DateTime<Utc>> {
        /// Creates a new [`Timeline`] with both `created_at` and `updated_at` set to the current UTC time.
        #[inline]
        #[must_use]
        pub fn now() -> Self {
            Self::from(Utc::now())
        }

        /// Creates a new [`Timeline`] with both `created_at` and `updated_at` set to the Unix epoch.
        #[inline]
        #[must_use]
        pub fn unix_epoch() -> Self {
            Self::from(DateTime::<Utc>::UNIX_EPOCH)
        }

        /// Creates a new [`Timeline`] with both `created_at` and `updated_at` set to the minimum value.
        #[inline]
        #[must_use]
        pub fn min() -> Self {
            Self::from(DateTime::<Utc>::MIN_UTC)
        }

        /// Creates a new [`Timeline`] with both `created_at` and `updated_at` set to the maximum value.
        #[inline]
        #[must_use]
        pub fn max() -> Self {
            Self::from(DateTime::<Utc>::MAX_UTC)
        }
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;

    impl<'de, T> serde::Deserialize<'de> for Timeline<T>
    where
        T: Ord + serde::Deserialize<'de>,
    {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            #[derive(serde::Deserialize)]
            struct Temp<T> {
                created_at: T,
                updated_at: T,
            }

            let t = Temp::deserialize(deserializer)?;
            Self::new(t.created_at, t.updated_at).map_err(serde::de::Error::custom)
        }
    }
}

#[cfg(feature = "sqlx")]
mod sqlx_impl {
    use super::*;

    impl<'r, R, T> sqlx::FromRow<'r, R> for Timeline<T>
    where
        R: sqlx::Row,
        &'r str: sqlx::ColumnIndex<R>,
        T: Ord + sqlx::Decode<'r, R::Database> + sqlx::Type<R::Database>,
    {
        fn from_row(row: &'r R) -> Result<Self, sqlx::Error> {
            let created_at: T = row.try_get("created_at")?;
            let updated_at: T = row.try_get("updated_at")?;

            Self::new(created_at, updated_at).map_err(|err| sqlx::Error::ColumnDecode {
                index: "updated_at".to_owned(),
                source: Box::new(err),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from() {
        // arrange
        let expected = 1000;

        // assert
        let time = Timeline::from(expected);

        // assert
        assert_eq!(time.created_at(), &expected);
        assert_eq!(time.updated_at(), &expected);
    }

    #[test]
    fn test_new_valid() -> Result<(), TimelineError> {
        // arrange
        let expected = 1000;

        // act
        let time = Timeline::new(expected, expected)?;

        // assert
        assert_eq!(time.created_at(), &expected);
        assert_eq!(time.updated_at(), &expected);
        Ok(())
    }

    #[test]
    fn test_new_invalid() {
        // arrange
        let expected = 1000;

        // act
        let time = Timeline::new(expected, expected - 100);

        // assert
        assert_eq!(time, Err(TimelineError::InvalidSequence));
    }

    #[test]
    fn test_update_valid() -> Result<(), TimelineError> {
        // arrange
        let old_value = 1000;
        let new_value = old_value + 100;
        let mut time = Timeline::new(old_value, old_value)?;

        // act
        time.update(new_value)?;

        // assert
        assert_eq!(time.created_at(), &old_value);
        assert_eq!(time.updated_at(), &new_value);
        Ok(())
    }

    #[test]
    fn test_update_invalid() -> Result<(), TimelineError> {
        // arrange
        let old_value = 1000;
        let new_value = old_value - 100;
        let mut time = Timeline::new(old_value, old_value)?;

        // act
        let result = time.update(new_value);

        // assert
        assert_eq!(result, Err(TimelineError::InvalidSequence));
        Ok(())
    }

    #[test]
    fn test_reset() -> Result<(), TimelineError> {
        // arrange
        let created = 1000;
        let updated = 1500;
        let mut time = Timeline::new(created, updated)?;

        // act
        time.reset();

        // assert
        assert_eq!(time.created_at(), &created);
        assert_eq!(time.updated_at(), &created);
        Ok(())
    }

    #[test]
    fn test_is_modified_not_modified() -> Result<(), TimelineError> {
        // arrange
        let value = 1000;
        let time = Timeline::new(value, value)?;

        // act
        let result = time.is_modified();

        // assert
        assert!(!result);
        Ok(())
    }

    #[test]
    fn test_is_modified_after_update() -> Result<(), TimelineError> {
        // arrange
        let created = 1000;
        let updated = 1500;
        let time = Timeline::new(created, updated)?;

        // act
        let result = time.is_modified();

        assert!(result);
        Ok(())
    }
}

#[cfg(all(test, feature = "chrono"))]
mod chrono_tests {
    use super::*;
    use chrono::{DateTime, Utc};

    #[test]
    fn test_now() {
        // act
        let time = Timeline::<DateTime<Utc>>::now();

        // assert
        assert_eq!(time.created_at(), time.updated_at());
        assert!(time.created_at() > &DateTime::<Utc>::MIN_UTC);
    }

    #[test]
    fn test_unix_epoch() {
        // act
        let time = Timeline::<DateTime<Utc>>::unix_epoch();

        // assert
        assert_eq!(time.created_at(), &DateTime::<Utc>::UNIX_EPOCH);
        assert_eq!(time.updated_at(), &DateTime::<Utc>::UNIX_EPOCH);
    }

    #[test]
    fn test_min() {
        // act
        let time = Timeline::<DateTime<Utc>>::min();

        // assert
        assert_eq!(time.created_at(), &DateTime::<Utc>::MIN_UTC);
        assert_eq!(time.updated_at(), &DateTime::<Utc>::MIN_UTC);
    }

    #[test]
    fn test_max() {
        // act
        let time = Timeline::<DateTime<Utc>>::max();

        // assert
        assert_eq!(time.created_at(), &DateTime::<Utc>::MAX_UTC);
        assert_eq!(time.updated_at(), &DateTime::<Utc>::MAX_UTC);
    }
}

#[cfg(all(test, feature = "serde"))]
mod serde_tests {
    use super::*;

    #[test]
    fn test_deserialize_valid() -> Result<(), serde_json::Error> {
        // arrange
        let expected = 1000;
        let json = r#"{"created_at": 1000, "updated_at": 1000}"#;

        // act
        let result = serde_json::from_str::<Timeline<i32>>(json)?;

        // assert
        assert_eq!(result.created_at(), &expected);
        assert_eq!(result.updated_at(), &expected);
        Ok(())
    }

    #[test]
    fn test_deserialize_invalid() {
        // arrange
        let json = r#"{"created_at": 1000, "updated_at": 500}"#;

        // act
        let result = serde_json::from_str::<Timeline<i32>>(json);

        // assert
        assert!(result.is_err());
    }
}

#[cfg(all(test, feature = "sqlx"))]
mod sqlx_tests {
    use super::*;
    use sqlx::Connection;
    use std::assert_matches;

    #[tokio::test]
    async fn test_sqlx_from_row_valid_boundary_values() -> Result<(), sqlx::Error> {
        // arrange
        let created_at = i64::MIN;
        let updated_at = i64::MAX;
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let timeline: Timeline<i64> = sqlx::query_as("SELECT ? AS created_at, ? AS updated_at")
            .bind(created_at)
            .bind(updated_at)
            .fetch_one(&mut connection)
            .await?;

        // assert
        assert_eq!(timeline.created_at(), &created_at);
        assert_eq!(timeline.updated_at(), &updated_at);
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_from_row_invalid_sequence() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let result = sqlx::query_as::<_, Timeline<i64>>("SELECT 2 AS created_at, 1 AS updated_at")
            .fetch_one(&mut connection)
            .await;

        // assert
        assert_matches!(
            result,
            Err(sqlx::Error::ColumnDecode { index, .. }) if index == "updated_at"
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_from_row_null_updated_at() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let result = sqlx::query_as::<_, Timeline<i64>>("SELECT 1 AS created_at, NULL AS updated_at")
            .fetch_one(&mut connection)
            .await;

        // assert
        assert_matches!(
            result,
            Err(sqlx::Error::ColumnDecode { index, .. }) if index == "updated_at"
        );
        Ok(())
    }

    #[tokio::test]
    async fn test_sqlx_from_row_missing_column() -> Result<(), sqlx::Error> {
        // arrange
        let mut connection = sqlx::SqliteConnection::connect("sqlite::memory:").await?;

        // act
        let result = sqlx::query_as::<_, Timeline<i64>>("SELECT 1 AS created_at")
            .fetch_one(&mut connection)
            .await;

        // assert
        assert_matches!(
            result,
            Err(sqlx::Error::ColumnNotFound(column)) if column == "updated_at"
        );
        Ok(())
    }
}
