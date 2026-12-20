// This is free and unencumbered software released into the public domain.

use crate::{XHandle, XId};

/// An X account, by its handle, its ID, or both, in which case the ID wins,
/// as it stays with the account when the handle changes.
///
/// There is no key of neither, so a key always names an account. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `XKey`.
///
/// ```
/// use known_types_x::{XHandle, XId, XKey};
///
/// let handle: XHandle = "jack".parse()?;
/// let id: XId = "12".parse()?;
/// let key = XKey::new(Some(handle.clone()), Some(id)).ok_or("no key")?;
/// assert_eq!(key, XKey::Both { handle: handle.clone(), id: id });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(XKey::from(handle).id(), None);
/// assert_eq!(XKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum XKey {
    /// The account by its handle alone.
    Handle(XHandle),
    /// The account by its ID alone.
    Id(XId),
    /// The account by its ID, and by its handle, which the ID wins over.
    Both {
        /// The account's handle.
        handle: XHandle,
        /// The account's ID.
        id: XId,
    },
}

known_types::impl_key!(XKey, XHandle, XId, "XKey", "jack", "12");
