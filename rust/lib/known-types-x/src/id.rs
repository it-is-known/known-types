// This is free and unencumbered software released into the public domain.

pub use known_types::id::ParseIdError;

/// An X ID, such as that of an account (aka user ID).
///
/// A positive integer, from 1 to `i64::MAX`. X gave its older accounts IDs
/// in sequence, such as 12 for [`jack`], and gives newer ones, as it does
/// posts and lists, as [Snowflake IDs][x-ids], which are unique across all of
/// X. X documents those as 64-bit unsigned integers, but a Snowflake ID has
/// 63 bits, so every ID fits an `i64`.
///
/// X's API gives IDs as strings of decimal digits, as JavaScript can't
/// represent every 64-bit integer: parse those with [`FromStr`].
///
/// ```
/// use known_types_x::XId;
///
/// let jack: XId = "12".parse()?;
/// assert_eq!(jack.get(), 12);
/// assert_eq!(jack.to_string(), "12");
/// assert!("012".parse::<XId>().is_err());
/// assert_eq!(XId::new(0), None);
/// # Ok::<(), known_types_x::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `XId`.
///
/// [`FromStr`]: core::str::FromStr
/// [`jack`]: https://x.com/jack
/// [x-ids]: https://docs.x.com/resources/fundamentals/x-ids
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct XId(core::num::NonZeroI64);

known_types::impl_integer_id!(XId, "XId");
