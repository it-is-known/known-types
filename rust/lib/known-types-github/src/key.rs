// This is free and unencumbered software released into the public domain.

use crate::{GithubHandle, GithubId};

/// A GitHub account, by its handle, its ID, or both, in which case the ID wins,
/// as it stays with the account when the handle changes.
///
/// There is no key of neither, so a key always names an account. See the
/// [shared key contract](known_types::key) for its conversions and
/// integrations, such as the GraphQL input object `GithubKey`.
///
/// ```
/// use known_types_github::{GithubHandle, GithubId, GithubKey};
///
/// let handle: GithubHandle = "octocat".parse()?;
/// let id: GithubId = "583231".parse()?;
/// let key = GithubKey::new(Some(handle.clone()), Some(id)).ok_or("no key")?;
/// assert_eq!(key, GithubKey::Both { handle: handle.clone(), id: id });
/// assert_eq!(key.id(), Some(&id));
/// assert_eq!(GithubKey::from(handle).id(), None);
/// assert_eq!(GithubKey::new(None, None), None);
/// # Ok::<(), Box<dyn core::error::Error>>(())
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum GithubKey {
    /// The account by its handle alone.
    Handle(GithubHandle),
    /// The account by its ID alone.
    Id(GithubId),
    /// The account by its ID, and by its handle, which the ID wins over.
    Both {
        /// The account's handle.
        handle: GithubHandle,
        /// The account's ID.
        id: GithubId,
    },
}

known_types::impl_key!(
    GithubKey,
    GithubHandle,
    GithubId,
    "GithubKey",
    "octocat",
    "583231"
);
