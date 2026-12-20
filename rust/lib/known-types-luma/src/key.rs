// This is free and unencumbered software released into the public domain.

use crate::{LumaHandle, LumaId};

/// A Luma user, by their handle, their ID, or both, in which case the ID wins,
/// as it stays with the user when the handle changes.
///
/// There is no key of neither, so a key always names a user. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `LumaKey`.
///
/// ```
/// use known_types_luma::{LumaHandle, LumaId, LumaKey};
///
/// let handle: LumaHandle = "alice_smith".parse()?;
/// let id: LumaId = "usr-WwivSefltvBKasR".parse()?;
/// let key = LumaKey::new(Some(handle.clone()), Some(id.clone())).ok_or("no key")?;
/// assert_eq!(key, LumaKey::Both { handle: handle.clone(), id: id.clone() });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(LumaKey::from(handle).id(), None);
/// assert_eq!(LumaKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum LumaKey {
    /// The user by their handle alone.
    Handle(LumaHandle),
    /// The user by their ID alone.
    Id(LumaId),
    /// The user by their ID, and by their handle, which the ID wins over.
    Both {
        /// The user's handle.
        handle: LumaHandle,
        /// The user's ID.
        id: LumaId,
    },
}

known_types::impl_key!(
    LumaKey,
    LumaHandle,
    LumaId,
    "LumaKey",
    "alice_smith",
    "usr-WwivSefltvBKasR"
);
