// This is free and unencumbered software released into the public domain.

use crate::{RedditHandle, RedditId};

/// A Reddit account, by its handle, its ID, or both, in which case the ID
/// wins, as in every platform's key.
///
/// There is no key of neither, so a key always names an account. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `RedditKey`.
///
/// ```
/// use known_types_reddit::{RedditHandle, RedditId, RedditKey};
///
/// let handle: RedditHandle = "arto".parse()?;
/// let id: RedditId = "6wfg".parse()?;
/// let key = RedditKey::new(Some(handle.clone()), Some(id.clone())).ok_or("no key")?;
/// assert_eq!(key, RedditKey::Both { handle: handle.clone(), id: id.clone() });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(RedditKey::from(handle).id(), None);
/// assert_eq!(RedditKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RedditKey {
    /// The account by its handle alone.
    Handle(RedditHandle),
    /// The account by its ID alone.
    Id(RedditId),
    /// The account by its ID, and by its handle, which the ID wins over.
    Both {
        /// The account's handle.
        handle: RedditHandle,
        /// The account's ID.
        id: RedditId,
    },
}

known_types::impl_key!(
    RedditKey,
    RedditHandle,
    RedditId,
    "RedditKey",
    "arto",
    "6wfg"
);
