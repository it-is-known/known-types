// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A Telegram handle (aka username) of a user, a bot, a group, or a channel.
///
/// Contains 1–32 ASCII letters, digits, or underscores, with a letter first,
/// no underscore last, and no two underscores in a row, as TDLib, Telegram's
/// own client library, checks a handle that it resolves. A new handle has
/// 5–32 characters, and a collectible one, sold on Fragment, may have 4, but
/// Telegram's own bots have shorter ones, such as [`@gif`], which TDLib sets
/// no minimum for. The words that Telegram reserves for new handles, such as
/// `admin` or `telegram`, aren't checked, as its own accounts use them (e.g.,
/// [`@telegram`]).
///
/// Parsing drops one optional `@`. Spelling is preserved; equality, ordering,
/// and hashing ignore ASCII case, as Telegram does.
///
/// See TDLib's [`is_valid_username`][tdlib], [`account.checkUsername`][check],
/// [collectible usernames][fragment], and the [FAQ][faq].
///
/// ```
/// use known_types_telegram::TelegramHandle;
///
/// let collectible: TelegramHandle = "@News".parse()?;
/// assert_eq!(collectible.as_str(), "News");
/// assert_eq!(collectible, "news".parse::<TelegramHandle>()?);
/// assert_eq!("gif".parse::<TelegramHandle>()?.as_str(), "gif");
/// assert!("1news".parse::<TelegramHandle>().is_err());
/// assert!("news__feed".parse::<TelegramHandle>().is_err());
/// # Ok::<(), known_types_telegram::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `TelegramHandle`.
///
/// [`@gif`]: https://t.me/gif
/// [`@telegram`]: https://t.me/telegram
/// [tdlib]: https://github.com/tdlib/td/blob/master/td/telegram/misc.cpp
/// [check]: https://core.telegram.org/method/account.checkUsername
/// [fragment]: https://core.telegram.org/api/fragment
/// [faq]: https://telegram.org/faq#q-what-can-i-use-as-my-username
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct TelegramHandle(String);

known_types::impl_handle!(TelegramHandle, 1, 32, "TelegramHandle");
known_types::impl_handle_comparison!(TelegramHandle);

impl TelegramHandle {
    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for TelegramHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').unwrap_or(input);
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "_")?;
        if !input.as_bytes()[0].is_ascii_alphabetic()
            || input.ends_with('_')
            || input.contains("__")
        {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input.into()))
    }
}

#[test]
fn test_telegram_handle_syntax() {
    for (input, stored) in [
        ("@TeleGram", "TeleGram"),
        ("News", "News"),
        ("user_123", "user_123"),
        ("gif", "gif"),
        ("a", "a"),
        ("a_1_b", "a_1_b"),
    ] {
        assert_eq!(
            input
                .parse::<TelegramHandle>()
                .expect("valid handle")
                .as_str(),
            stored
        );
    }
    for input in [
        "@",
        "@@Telegram",
        "_alice",
        "_",
        "alice__smith",
        "a__",
        "1alice",
        "alice_",
        "alice.smith",
        "alice-smith",
        "alice smith",
        "álîce",
        "alice\n",
    ] {
        assert!(
            input.parse::<TelegramHandle>().is_err(),
            "accepted {input:?}"
        );
    }
}
