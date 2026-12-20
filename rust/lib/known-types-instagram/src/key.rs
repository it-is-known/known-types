// This is free and unencumbered software released into the public domain.

use crate::{InstagramHandle, InstagramId};

/// An Instagram account, by its handle, its ID, or both, in which case the ID wins,
/// as it stays with the account when the handle changes.
///
/// There is no key of neither, so a key always names an account. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `InstagramKey`.
///
/// ```
/// use known_types_instagram::{InstagramHandle, InstagramId, InstagramKey};
///
/// let handle: InstagramHandle = "instagram".parse()?;
/// let id: InstagramId = "25025320".parse()?;
/// let key = InstagramKey::new(Some(handle.clone()), Some(id)).ok_or("no key")?;
/// assert_eq!(key, InstagramKey::Both { handle: handle.clone(), id: id });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(InstagramKey::from(handle).id(), None);
/// assert_eq!(InstagramKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum InstagramKey {
    /// The account by its handle alone.
    Handle(InstagramHandle),
    /// The account by its ID alone.
    Id(InstagramId),
    /// The account by its ID, and by its handle, which the ID wins over.
    Both {
        /// The account's handle.
        handle: InstagramHandle,
        /// The account's ID.
        id: InstagramId,
    },
}

known_types::impl_key!(
    InstagramKey,
    InstagramHandle,
    InstagramId,
    "InstagramKey",
    "instagram",
    "25025320"
);
