// This is free and unencumbered software released into the public domain.

pub use known_types::id::ParseIdError;

/// The ID of a LinkedIn member.
///
/// A positive integer, which LinkedIn keeps for a member, as in a
/// `urn:li:member:{id}` URN, rather than the string that its API scopes to
/// an app, as in a `urn:li:person:{id}` URN (e.g., `-f_Ut43FoQ`), which this
/// type doesn't take.
///
/// ```
/// use known_types_linkedin::LinkedinId;
///
/// let member: LinkedinId = "52473".parse()?;
/// assert_eq!(member.get(), 52473);
/// assert!("-f_Ut43FoQ".parse::<LinkedinId>().is_err());
/// # Ok::<(), known_types_linkedin::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named
/// `LinkedinId`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LinkedinId(core::num::NonZeroI64);

known_types::impl_integer_id!(LinkedinId, "LinkedinId");
