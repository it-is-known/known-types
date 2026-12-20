// This is free and unencumbered software released into the public domain.

use crate::{LinkedinHandle, LinkedinId};

/// A LinkedIn member, by its handle, its ID, or both, in which case the ID wins,
/// as it stays with the member when the handle changes.
///
/// There is no key of neither, so a key always names a member. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `LinkedinKey`.
///
/// ```
/// use known_types_linkedin::{LinkedinHandle, LinkedinId, LinkedinKey};
///
/// let handle: LinkedinHandle = "alice-smith".parse()?;
/// let id: LinkedinId = "52473".parse()?;
/// let key = LinkedinKey::new(Some(handle.clone()), Some(id)).ok_or("no key")?;
/// assert_eq!(key, LinkedinKey::Both { handle: handle.clone(), id: id });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(LinkedinKey::from(handle).id(), None);
/// assert_eq!(LinkedinKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum LinkedinKey {
    /// The member by its handle alone.
    Handle(LinkedinHandle),
    /// The member by its ID alone.
    Id(LinkedinId),
    /// The member by its ID, and by its handle, which the ID wins over.
    Both {
        /// The member's handle.
        handle: LinkedinHandle,
        /// The member's ID.
        id: LinkedinId,
    },
}

known_types::impl_key!(
    LinkedinKey,
    LinkedinHandle,
    LinkedinId,
    "LinkedinKey",
    "alice-smith",
    "52473"
);
