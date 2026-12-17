// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// An X handle (aka username).
///
/// Contains 1–20 ASCII letters, digits, or underscores, in any position, as
/// X's API takes a username: its lookups check `^[A-Za-z0-9_]{1,20}$`. A user
/// can register 5–15 characters today, but older accounts have both shorter
/// handles, such as [`X`] and [`123`], and longer ones, such as
/// [`richardrushfield`] (16 characters), and a bot created through the API
/// can have 5–20. The words that X bans in a new handle, such as `Twitter`
/// and `Admin`, aren't checked, as X's own accounts use them.
///
/// Parsing drops one optional `@`. Spelling is preserved, while equality,
/// ordering, and hashing ignore ASCII case, as X's lookups do.
///
/// # Legacy compatibility
///
/// [X's current help page] specifies 15 characters. Twitter's archived [2010]
/// and [2016] help pages also describe that limit, but the 2010 page explicitly
/// preserves longer "early bird" usernames without publishing their hard upper
/// bound. A Twitter engineer put it at 20 in [2011], as [twitter-text], the
/// library that Twitter used to find mentions, still does, and X's
/// [OpenAPI spec] uses 20 for both lookups and new bots. Longer inputs are
/// rejected, never truncated.
///
/// ```
/// use known_types_x::XHandle;
///
/// let legacy: XHandle = "@richardrushfield".parse()?;
/// assert_eq!(legacy.as_str(), "richardrushfield");
/// assert!(legacy.as_str().len() > XHandle::CURRENT_MAX_LENGTH);
/// # Ok::<(), known_types_x::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) and
/// [crate-level integration recipes](crate). With `async-graphql`, the scalar
/// is named `XHandle`.
///
/// [X's current help page]: https://help.x.com/en/managing-your-account/x-username-rules
/// [2010]: https://web.archive.org/web/20100718125730/http://support.twitter.com/entries/14609-how-to-change-your-username
/// [2016]: https://web.archive.org/web/20161203051256/https://support.twitter.com/articles/14609
/// [`richardrushfield`]: https://x.com/richardrushfield
/// [`X`]: https://x.com/X
/// [`123`]: https://x.com/123
/// [2011]: https://groups.google.com/g/twitter-development-talk/c/Fff5M-CqFew
/// [twitter-text]: https://github.com/twitter/twitter-text/blob/master/js/src/regexp/validMentionOrList.js
/// [OpenAPI spec]: https://api.x.com/2/openapi.json
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct XHandle(String);

known_types::impl_handle!(XHandle, 1, 20, "XHandle");
known_types::impl_handle_comparison!(XHandle);

impl XHandle {
    /// Current X username maximum for new registrations and edits.
    pub const CURRENT_MAX_LENGTH: usize = 15;
    /// Historical compatibility maximum used by legacy Twitter accounts, and
    /// the current maximum for bots created through X's API.
    pub const HISTORICAL_MAX_LENGTH: usize = 20;

    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for XHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').unwrap_or(input);
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "_")?;
        Ok(Self(input.into()))
    }
}

#[cfg(feature = "libsql")]
impl Into<libsql::Value> for XHandle {
    fn into(self) -> libsql::Value {
        libsql::Value::Text(self.0)
    }
}

#[cfg(feature = "libsql")]
impl Into<libsql::Value> for &XHandle {
    fn into(self) -> libsql::Value {
        libsql::Value::Text(self.0.clone())
    }
}

#[test]
fn test_x_handle_syntax() {
    for (input, stored) in [
        ("@PlayItAgainSam", "PlayItAgainSam"),
        ("@a", "a"),
        ("_", "_"),
        ("123", "123"),
        ("@_Some_User_", "_Some_User_"),
        ("abcdefghijklmno", "abcdefghijklmno"),
        ("@richardrushfield", "richardrushfield"),
        ("abcdefghijklmnopqrst", "abcdefghijklmnopqrst"),
    ] {
        assert_eq!(
            input.parse::<XHandle>().expect("valid handle").as_str(),
            stored
        );
    }
    for input in [
        "@",
        "@@alice",
        "alice@",
        " alice",
        "alice ",
        "a-b",
        "a.b",
        "a/b",
        "a\0b",
        "álîce",
        "abcdefghijklmnopqrstu",
    ] {
        assert!(input.parse::<XHandle>().is_err(), "accepted {input:?}");
    }
}
