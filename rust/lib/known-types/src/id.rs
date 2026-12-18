// This is free and unencumbered software released into the public domain.

//! Shared validation and errors for the IDs that platforms give accounts.
//!
//! The platform crates expose an ID type beside their handle type, such as
//! [`XId`] beside `XHandle`. A handle is what a person picks and may change;
//! an ID is what the platform assigns and keeps, so it follows an account
//! through a change of its handle. Each type documents its own form and
//! upstream references.
//!
//! # Integer IDs
//!
//! Most platforms give an account a positive integer, which every type keeps
//! as an `i64`, from 1 to `i64::MAX`: that is how the platforms' own APIs and
//! a PostgreSQL `bigint` take them. Such a type is `Copy`, and needs neither
//! `alloc` nor `std`. It is constructed with [`FromStr`](core::str::FromStr)
//! from decimal digits alone, without a sign or a leading zero, or with
//! `TryFrom<i64>` or `TryFrom<u64>`; `get()` returns the integer, and
//! `Display` prints it in decimal, which parses back to the same ID.
//!
//! # Text IDs
//!
//! A platform that gives an account a string instead, such as Luma, has a
//! type like a handle's: it requires `alloc`, keeps its string private, and
//! is constructed with `FromStr`, `TryFrom<&str>`, or `TryFrom<String>`.
//! Equality, ordering, and hashing compare the string exactly, as such IDs
//! are case-sensitive.
//!
//! # Integrations
//!
//! IDs support the integrations that handles do, by the same features, and
//! validate whatever they decode, failing with [`ParseIdError`]:
//!
//! Feature | Behavior
//! --- | ---
//! `serde` | An integer ID as an integer, and a text ID as a string.
//! `async-graphql` | A scalar named for the type, such as `XId`, and a connection cursor. An integer ID is output as an integer, and is input as one or as a string of its digits, as a client in JavaScript can't represent every 64-bit integer.
//! `sqlx` | `Type`, `Encode`, and validating `Decode`: an integer ID over `i64` (e.g., `bigint`), and a text ID over `String`.
//! `sqlx-postgres` | Arrays, as for handles.
//!
//! [`XId`]: https://docs.rs/known-types-x/latest/known_types_x/struct.XId.html

use core::fmt;

/// An invalid account ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ParseIdError {
    /// The ID is empty.
    Empty,
    /// The ID contains a character that the upstream does not permit.
    InvalidCharacter(char),
    /// The characters are individually permitted, but their arrangement is
    /// not, such as a leading zero, or a missing prefix.
    InvalidFormat,
    /// The ID is zero or negative, or exceeds the largest that the type
    /// takes.
    OutOfRange,
}

impl fmt::Display for ParseIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("ID must not be empty"),
            Self::InvalidCharacter(c) => write!(f, "invalid character in ID: {c:?}"),
            Self::InvalidFormat => f.write_str("invalid ID format"),
            Self::OutOfRange => f.write_str("ID out of range"),
        }
    }
}

impl core::error::Error for ParseIdError {}

/// Parse a positive integer ID from its decimal digits, without a sign or a
/// leading zero, from 1 to `i64::MAX`.
///
/// ```
/// use known_types::id::{ParseIdError, parse_positive_decimal};
///
/// assert_eq!(parse_positive_decimal("12"), Ok(12));
/// assert_eq!(parse_positive_decimal("012"), Err(ParseIdError::InvalidFormat));
/// assert_eq!(parse_positive_decimal("0"), Err(ParseIdError::OutOfRange));
/// assert_eq!(parse_positive_decimal("+12"), Err(ParseIdError::InvalidCharacter('+')));
/// ```
pub fn parse_positive_decimal(input: &str) -> Result<i64, ParseIdError> {
    if input.is_empty() {
        return Err(ParseIdError::Empty);
    }
    if let Some(c) = input.chars().find(|c| !c.is_ascii_digit()) {
        return Err(ParseIdError::InvalidCharacter(c));
    }
    match input.parse::<i64>() {
        Ok(0) => Err(ParseIdError::OutOfRange),
        Ok(_) if input.starts_with('0') => Err(ParseIdError::InvalidFormat),
        Ok(value) => Ok(value),
        Err(_) => Err(ParseIdError::OutOfRange),
    }
}

/// Validate a positive integer ID, from 1 to `i64::MAX`.
pub const fn validate_positive(value: i64) -> Result<i64, ParseIdError> {
    if value > 0 {
        Ok(value)
    } else {
        Err(ParseIdError::OutOfRange)
    }
}

// Kept in one place so that a new integration cannot accidentally construct an
// unchecked ID. Feature gates are evaluated in the invoking crate.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_integer_id {
    ($id:ident, $scalar_name:literal) => {
        impl $id {
            /// Returns the ID, if `value` is positive.
            #[must_use]
            pub const fn new(value: i64) -> Option<Self> {
                if value > 0 { Some(Self(value)) } else { None }
            }

            /// Returns the ID as an integer, which is positive.
            #[must_use]
            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl core::fmt::Display for $id {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                core::fmt::Display::fmt(&self.0, f)
            }
        }

        impl core::str::FromStr for $id {
            type Err = $crate::id::ParseIdError;

            fn from_str(input: &str) -> Result<Self, Self::Err> {
                $crate::id::parse_positive_decimal(input).map(Self)
            }
        }

        impl TryFrom<i64> for $id {
            type Error = $crate::id::ParseIdError;

            fn try_from(value: i64) -> Result<Self, Self::Error> {
                $crate::id::validate_positive(value).map(Self)
            }
        }

        impl TryFrom<u64> for $id {
            type Error = $crate::id::ParseIdError;

            fn try_from(value: u64) -> Result<Self, Self::Error> {
                let value =
                    i64::try_from(value).map_err(|_| $crate::id::ParseIdError::OutOfRange)?;
                Self::try_from(value)
            }
        }

        impl From<$id> for i64 {
            fn from(id: $id) -> Self {
                id.0
            }
        }

        impl From<$id> for u64 {
            fn from(id: $id) -> Self {
                id.0.unsigned_abs()
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $id {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_i64(self.0)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $id {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <i64 as serde::Deserialize>::deserialize(deserializer)?;
                Self::try_from(value).map_err(serde::de::Error::custom)
            }
        }

        #[cfg(feature = "async-graphql")]
        #[async_graphql::Scalar(name = $scalar_name)]
        impl async_graphql::ScalarType for $id {
            fn parse(value: async_graphql::Value) -> async_graphql::InputValueResult<Self> {
                match value {
                    async_graphql::Value::Number(number) => match number.as_i64() {
                        Some(value) => Self::try_from(value),
                        None if number.is_f64() => Err($crate::id::ParseIdError::InvalidFormat),
                        None => Err($crate::id::ParseIdError::OutOfRange),
                    }
                    .map_err(async_graphql::InputValueError::custom),
                    async_graphql::Value::String(input) => input
                        .parse()
                        .map_err(async_graphql::InputValueError::custom),
                    value => Err(async_graphql::InputValueError::expected_type(value)),
                }
            }

            fn is_valid(value: &async_graphql::Value) -> bool {
                match value {
                    async_graphql::Value::Number(number) => {
                        number.as_i64().is_some_and(|value| value > 0)
                    }
                    async_graphql::Value::String(input) => input.parse::<Self>().is_ok(),
                    _ => false,
                }
            }

            fn to_value(&self) -> async_graphql::Value {
                async_graphql::Value::Number(self.0.into())
            }
        }

        #[cfg(feature = "async-graphql")]
        impl async_graphql::connection::CursorType for $id {
            type Error = $crate::id::ParseIdError;

            fn decode_cursor(input: &str) -> Result<Self, Self::Error> {
                input.parse()
            }

            fn encode_cursor(&self) -> alloc::string::String {
                alloc::string::ToString::to_string(&self.0)
            }
        }

        #[cfg(feature = "sqlx")]
        impl<DB: sqlx::Database> sqlx::Type<DB> for $id
        where
            i64: sqlx::Type<DB>,
        {
            fn type_info() -> DB::TypeInfo {
                <i64 as sqlx::Type<DB>>::type_info()
            }

            fn compatible(ty: &DB::TypeInfo) -> bool {
                <i64 as sqlx::Type<DB>>::compatible(ty)
            }
        }

        #[cfg(feature = "sqlx-postgres")]
        impl sqlx::postgres::PgHasArrayType for $id {
            fn array_type_info() -> sqlx::postgres::PgTypeInfo {
                <i64 as sqlx::postgres::PgHasArrayType>::array_type_info()
            }

            fn array_compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
                <i64 as sqlx::postgres::PgHasArrayType>::array_compatible(ty)
            }
        }

        #[cfg(feature = "sqlx")]
        impl<'q, DB: sqlx::Database> sqlx::Encode<'q, DB> for $id
        where
            i64: sqlx::Encode<'q, DB>,
        {
            fn encode_by_ref(
                &self,
                buf: &mut DB::ArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                <i64 as sqlx::Encode<DB>>::encode_by_ref(&self.0, buf)
            }

            fn produces(&self) -> Option<DB::TypeInfo> {
                <i64 as sqlx::Encode<DB>>::produces(&self.0)
            }

            fn size_hint(&self) -> usize {
                <i64 as sqlx::Encode<DB>>::size_hint(&self.0)
            }
        }

        #[cfg(feature = "sqlx")]
        impl<'r, DB: sqlx::Database> sqlx::Decode<'r, DB> for $id
        where
            i64: sqlx::Decode<'r, DB>,
        {
            fn decode(value: DB::ValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
                let value = <i64 as sqlx::Decode<DB>>::decode(value)?;
                Self::try_from(value).map_err(Into::into)
            }
        }

        #[cfg(test)]
        mod integer_id_tests {
            extern crate alloc;

            use super::$id;
            use alloc::string::ToString;
            use $crate::id::ParseIdError;

            #[test]
            fn bounds_and_conversions() {
                for value in [1, 12, i64::MAX] {
                    let id = $id::new(value).expect("valid ID");
                    assert_eq!(id.get(), value);
                    assert_eq!(i64::from(id), value);
                    assert_eq!(u64::from(id), value as u64);
                    assert_eq!($id::try_from(value), Ok(id));
                    assert_eq!($id::try_from(value as u64), Ok(id));
                    assert_eq!(id.to_string().parse::<$id>(), Ok(id));
                }
                for value in [i64::MIN, -1, 0] {
                    assert_eq!($id::new(value), None);
                    assert_eq!($id::try_from(value), Err(ParseIdError::OutOfRange));
                }
                assert_eq!($id::try_from(0_u64), Err(ParseIdError::OutOfRange));
                assert_eq!(
                    $id::try_from(i64::MAX as u64 + 1),
                    Err(ParseIdError::OutOfRange)
                );
            }

            #[test]
            fn parsing_takes_canonical_decimal_digits() {
                assert_eq!("12".parse::<$id>().map($id::get), Ok(12));
                for (input, error) in [
                    ("", ParseIdError::Empty),
                    ("0", ParseIdError::OutOfRange),
                    ("00", ParseIdError::OutOfRange),
                    ("012", ParseIdError::InvalidFormat),
                    ("+12", ParseIdError::InvalidCharacter('+')),
                    ("-12", ParseIdError::InvalidCharacter('-')),
                    (" 12", ParseIdError::InvalidCharacter(' ')),
                    ("12\n", ParseIdError::InvalidCharacter('\n')),
                    ("1_000", ParseIdError::InvalidCharacter('_')),
                    ("١٢", ParseIdError::InvalidCharacter('١')),
                    ("9223372036854775808", ParseIdError::OutOfRange),
                ] {
                    assert_eq!(input.parse::<$id>(), Err(error), "{input:?}");
                }
            }

            #[cfg(feature = "serde")]
            #[test]
            fn serde_cannot_bypass_validation() {
                use serde::Deserialize;
                use serde::de::value::{Error, I64Deserializer, StrDeserializer, U64Deserializer};

                let id = $id::deserialize(I64Deserializer::<Error>::new(12)).expect("valid ID");
                assert_eq!(id.get(), 12);
                assert!($id::deserialize(I64Deserializer::<Error>::new(0)).is_err());
                assert!($id::deserialize(I64Deserializer::<Error>::new(-12)).is_err());
                assert!($id::deserialize(U64Deserializer::<Error>::new(u64::MAX)).is_err());
                assert!($id::deserialize(StrDeserializer::<Error>::new("12")).is_err());
            }

            #[cfg(feature = "async-graphql")]
            #[test]
            fn graphql_and_cursors_cannot_bypass_validation() {
                use async_graphql::{InputType, Number, ScalarType, Value, connection::CursorType};

                assert_eq!(<$id as InputType>::type_name(), stringify!($id));
                let id = $id::new(12).expect("valid ID");
                assert_eq!(<$id as ScalarType>::to_value(&id), Value::Number(12.into()));
                for value in [Value::Number(12.into()), Value::String("12".into())] {
                    assert!(<$id as ScalarType>::is_valid(&value));
                    assert_eq!(<$id as ScalarType>::parse(value).ok(), Some(id));
                }
                for value in [
                    Value::Number(0.into()),
                    Value::Number((-12).into()),
                    Value::Number(u64::MAX.into()),
                    Value::Number(Number::from_f64(12.5).expect("finite")),
                    Value::String("012".into()),
                    Value::Boolean(true),
                ] {
                    assert!(!<$id as ScalarType>::is_valid(&value));
                    assert!(<$id as ScalarType>::parse(value).is_err());
                }
                assert_eq!(id.encode_cursor(), "12");
                assert_eq!($id::decode_cursor("12"), Ok(id));
                assert!($id::decode_cursor("0").is_err());
            }
        }
    };
}

// Kept in one place so that a new integration cannot accidentally construct an
// unchecked ID. Feature gates are evaluated in the invoking crate, which
// derives `Eq`, `Ord`, and `Hash` over the string.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_text_id {
    ($id:ident, $scalar_name:literal) => {
        impl $id {
            /// Borrow the validated ID.
            pub fn as_str(&self) -> &str {
                &self.0
            }

            /// Consume the ID and return its string.
            pub fn into_string(self) -> alloc::string::String {
                self.0
            }
        }

        impl AsRef<str> for $id {
            fn as_ref(&self) -> &str {
                self.as_str()
            }
        }

        impl core::fmt::Display for $id {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl TryFrom<&str> for $id {
            type Error = $crate::id::ParseIdError;

            fn try_from(input: &str) -> Result<Self, Self::Error> {
                input.parse()
            }
        }

        impl TryFrom<alloc::string::String> for $id {
            type Error = $crate::id::ParseIdError;

            fn try_from(input: alloc::string::String) -> Result<Self, Self::Error> {
                input.parse()
            }
        }

        impl From<$id> for alloc::string::String {
            fn from(id: $id) -> Self {
                id.0
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $id {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $id {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let input = <alloc::string::String as serde::Deserialize>::deserialize(deserializer)?;
                input.parse().map_err(serde::de::Error::custom)
            }
        }

        #[cfg(feature = "async-graphql")]
        #[async_graphql::Scalar(name = $scalar_name)]
        impl async_graphql::ScalarType for $id {
            fn parse(value: async_graphql::Value) -> async_graphql::InputValueResult<Self> {
                match value {
                    async_graphql::Value::String(input) => input
                        .parse()
                        .map_err(async_graphql::InputValueError::custom),
                    value => Err(async_graphql::InputValueError::expected_type(value)),
                }
            }

            fn is_valid(value: &async_graphql::Value) -> bool {
                matches!(value, async_graphql::Value::String(input) if input.parse::<Self>().is_ok())
            }

            fn to_value(&self) -> async_graphql::Value {
                async_graphql::Value::String(self.0.clone())
            }
        }

        #[cfg(feature = "async-graphql")]
        impl async_graphql::connection::CursorType for $id {
            type Error = $crate::id::ParseIdError;

            fn decode_cursor(input: &str) -> Result<Self, Self::Error> {
                input.parse()
            }

            fn encode_cursor(&self) -> alloc::string::String {
                self.0.clone()
            }
        }

        #[cfg(feature = "sqlx")]
        impl<DB: sqlx::Database> sqlx::Type<DB> for $id
        where
            alloc::string::String: sqlx::Type<DB>,
        {
            fn type_info() -> DB::TypeInfo {
                <alloc::string::String as sqlx::Type<DB>>::type_info()
            }

            fn compatible(ty: &DB::TypeInfo) -> bool {
                <alloc::string::String as sqlx::Type<DB>>::compatible(ty)
            }
        }

        #[cfg(feature = "sqlx-postgres")]
        impl sqlx::postgres::PgHasArrayType for $id {
            fn array_type_info() -> sqlx::postgres::PgTypeInfo {
                <alloc::string::String as sqlx::postgres::PgHasArrayType>::array_type_info()
            }

            fn array_compatible(ty: &sqlx::postgres::PgTypeInfo) -> bool {
                <alloc::string::String as sqlx::postgres::PgHasArrayType>::array_compatible(ty)
            }
        }

        #[cfg(feature = "sqlx")]
        impl<'q, DB: sqlx::Database> sqlx::Encode<'q, DB> for $id
        where
            alloc::string::String: sqlx::Encode<'q, DB>,
        {
            fn encode_by_ref(
                &self,
                buf: &mut DB::ArgumentBuffer,
            ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
                <alloc::string::String as sqlx::Encode<DB>>::encode_by_ref(&self.0, buf)
            }

            fn produces(&self) -> Option<DB::TypeInfo> {
                <alloc::string::String as sqlx::Encode<DB>>::produces(&self.0)
            }

            fn size_hint(&self) -> usize {
                <alloc::string::String as sqlx::Encode<DB>>::size_hint(&self.0)
            }
        }

        #[cfg(feature = "sqlx")]
        impl<'r, DB: sqlx::Database> sqlx::Decode<'r, DB> for $id
        where
            alloc::string::String: sqlx::Decode<'r, DB>,
        {
            fn decode(value: DB::ValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
                let input = <alloc::string::String as sqlx::Decode<DB>>::decode(value)?;
                input.parse().map_err(Into::into)
            }
        }
    };
}
