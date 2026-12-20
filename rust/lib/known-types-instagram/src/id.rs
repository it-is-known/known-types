// This is free and unencumbered software released into the public domain.

pub use known_types::id::ParseIdError;

/// The ID of an Instagram account.
///
/// A positive integer, Instagram's own, such as 25025320 for [`instagram`],
/// rather than the ID that Meta's Graph API gives a professional account,
/// which differs.
///
/// ```
/// use known_types_instagram::InstagramId;
///
/// let instagram: InstagramId = "25025320".parse()?;
/// assert_eq!(instagram.get(), 25025320);
/// # Ok::<(), known_types_instagram::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named
/// `InstagramId`.
///
/// [`instagram`]: https://www.instagram.com/instagram/
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InstagramId(core::num::NonZeroI64);

known_types::impl_integer_id!(InstagramId, "InstagramId");
