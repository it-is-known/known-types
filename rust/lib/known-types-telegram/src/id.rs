// This is free and unencumbered software released into the public domain.

pub use known_types::id::ParseIdError;

/// The ID of a Telegram account: a user, a bot, a group, or a channel.
///
/// A positive integer, as Telegram's own API (MTProto) gives it: from 1 to
/// 2<sup>40</sup> − 1 for a user or a bot, and below 10<sup>12</sup> for a
/// group or a channel. Users, groups, and channels each count IDs of their
/// own, which overlap, so an ID alone doesn't tell which kind of account it
/// is. The Bot API gives a group or a channel a negative ID instead, which
/// this type doesn't take, though it gives a user the same ID.
///
/// ```
/// use known_types_telegram::TelegramId;
///
/// let id: TelegramId = "777000".parse()?;
/// assert_eq!(id.get(), 777000);
/// assert!("-1001234567890".parse::<TelegramId>().is_err());
/// # Ok::<(), known_types_telegram::ParseIdError>(())
/// ```
///
/// See [Bot API dialog IDs][ids], and the [shared ID
/// contract](known_types::id) for conversion and integration behavior. With
/// `async-graphql`, the scalar is named `TelegramId`.
///
/// [ids]: https://core.telegram.org/api/bots/ids
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TelegramId(core::num::NonZeroI64);

known_types::impl_integer_id!(TelegramId, "TelegramId");
