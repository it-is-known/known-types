// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A Reddit handle (aka username) of an account, as in
/// `reddit.com/user/{handle}`.
///
/// Contains 3–20 ASCII letters, digits, underscores, or hyphens, anywhere in
/// it, as Reddit's signup requires in its [archived source][validator]
/// (`MIN_USERNAME_LENGTH`, `MAX_USERNAME_LENGTH`, and `chkuser`, whose
/// `user_rx` takes `\w` and `-`, and whose `str()` fails for a non-ASCII
/// name). Reddit writes a handle as `u/{handle}` too, which this type
/// doesn't take, nor `[deleted]`, which Reddit shows for the author of a
/// deleted account's posts. An account also has an ID: see
/// [`RedditId`](crate::RedditId).
///
/// Spelling is preserved; equality, ordering, and hashing ignore ASCII case,
/// as Reddit's lookups do, which compare names in lowercase
/// (`Account._by_name` in its [archived source][account]): `ARTO` finds the
/// account `arto`.
///
/// ```
/// use known_types_reddit::RedditHandle;
///
/// let handle: RedditHandle = "Arto".parse()?;
/// assert_eq!(handle.as_str(), "Arto");
/// assert_eq!(handle, "arto".parse::<RedditHandle>()?);
/// assert!("u/arto".parse::<RedditHandle>().is_err());
/// assert!("ab".parse::<RedditHandle>().is_err());
/// # Ok::<(), known_types_reddit::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named
/// `RedditHandle`.
///
/// [validator]: https://github.com/reddit-archive/reddit/blob/master/r2/r2/lib/validator/validator.py
/// [account]: https://github.com/reddit-archive/reddit/blob/master/r2/r2/models/account.py
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct RedditHandle(String);

known_types::impl_handle!(RedditHandle, 3, 20, "RedditHandle");
known_types::impl_handle_comparison!(RedditHandle);

impl RedditHandle {
    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for RedditHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "_-")?;
        Ok(Self(input.into()))
    }
}

#[test]
fn test_reddit_handle_syntax() {
    for input in [
        "abc",
        "arto",
        "Arto",
        "spez",
        "a_1",
        "a-b",
        "-ab",
        "ab_",
        "_-_",
        "123",
        "x".repeat(20).as_str(),
    ] {
        assert_eq!(
            input
                .parse::<RedditHandle>()
                .expect("valid handle")
                .as_str(),
            input
        );
    }
    for (input, error) in [
        ("", ParseHandleError::TooShort { min: 3 }),
        ("ab", ParseHandleError::TooShort { min: 3 }),
        (
            "x".repeat(21).as_str(),
            ParseHandleError::TooLong { max: 20 },
        ),
        ("u/arto", ParseHandleError::InvalidCharacter('/')),
        ("/u/arto", ParseHandleError::InvalidCharacter('/')),
        ("@arto", ParseHandleError::InvalidCharacter('@')),
        ("[deleted]", ParseHandleError::InvalidCharacter('[')),
        ("a.b", ParseHandleError::InvalidCharacter('.')),
        ("a b", ParseHandleError::InvalidCharacter(' ')),
        ("arto\n", ParseHandleError::InvalidCharacter('\n')),
        ("Élodie", ParseHandleError::InvalidCharacter('É')),
    ] {
        assert_eq!(input.parse::<RedditHandle>(), Err(error), "{input:?}");
    }
}

#[test]
fn test_reddit_handle_ignores_case() {
    use core::cmp::Ordering;

    let lower: RedditHandle = "arto".parse().expect("valid handle");
    let upper: RedditHandle = "ARTO".parse().expect("valid handle");
    assert_eq!(lower, upper);
    assert_eq!(lower.cmp(&upper), Ordering::Equal);
    assert_eq!(upper.as_str(), "ARTO");
}
