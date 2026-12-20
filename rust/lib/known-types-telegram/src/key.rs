// This is free and unencumbered software released into the public domain.

use crate::{TelegramHandle, TelegramId};

/// A Telegram account, by its handle, its ID, or both, in which case the ID wins,
/// as it stays with the account when the handle changes.
///
/// There is no key of neither, so a key always names an account. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `TelegramKey`.
///
/// ```
/// use known_types_telegram::{TelegramHandle, TelegramId, TelegramKey};
///
/// let handle: TelegramHandle = "alice_smith".parse()?;
/// let id: TelegramId = "123456789".parse()?;
/// let key = TelegramKey::new(Some(handle.clone()), Some(id)).ok_or("no key")?;
/// assert_eq!(key, TelegramKey::Both { handle: handle.clone(), id: id });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(TelegramKey::from(handle).id(), None);
/// assert_eq!(TelegramKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum TelegramKey {
    /// The account by its handle alone.
    Handle(TelegramHandle),
    /// The account by its ID alone.
    Id(TelegramId),
    /// The account by its ID, and by its handle, which the ID wins over.
    Both {
        /// The account's handle.
        handle: TelegramHandle,
        /// The account's ID.
        id: TelegramId,
    },
}

known_types::impl_key!(
    TelegramKey,
    TelegramHandle,
    TelegramId,
    "TelegramKey",
    "alice_smith",
    "123456789"
);
