// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
pub use known_types::id::ParseIdError;

/// The ID of a Reddit account, such as `6wfg`, that of `u/arto`.
///
/// Contains 1–13 lowercase ASCII letters or digits, without a leading zero:
/// a positive 64-bit integer in base 36, from `1` to `1y2p0ij32e8e7`
/// (`i64::MAX`), as Reddit writes the IDs of the things that it keeps
/// (`to36` in its [archived source][utils]), never with an uppercase letter,
/// a leading zero, or a sign. Reddit's API gives an account's ID as its
/// `id`, and its [JSON documentation][json] calls `t2_` and the ID (e.g.,
/// `t2_6wfg`) the account's fullname, which this type doesn't take. An
/// account also has a handle: see [`RedditHandle`].
///
/// Equality, ordering, and hashing compare the ID exactly, as text, so `z`
/// (35) sorts after `10` (36).
///
/// ```
/// use known_types_reddit::RedditId;
///
/// let id: RedditId = "6wfg".parse()?;
/// assert_eq!(id.as_str(), "6wfg");
/// assert!("6WFG".parse::<RedditId>().is_err());
/// assert!("t2_6wfg".parse::<RedditId>().is_err());
/// assert!("06wfg".parse::<RedditId>().is_err());
/// # Ok::<(), known_types_reddit::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named
/// `RedditId`.
///
/// [`RedditHandle`]: crate::RedditHandle
/// [utils]: https://github.com/reddit-archive/reddit/blob/master/r2/r2/lib/utils/_utils.pyx
/// [json]: https://github.com/reddit-archive/reddit/wiki/JSON
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RedditId(String);

known_types::impl_text_id!(RedditId, "RedditId");

impl FromStr for RedditId {
    type Err = ParseIdError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.is_empty() {
            return Err(ParseIdError::Empty);
        }
        if let Some(c) = input
            .chars()
            .find(|c| !c.is_ascii_digit() && !c.is_ascii_lowercase())
        {
            return Err(ParseIdError::InvalidCharacter(c));
        }
        // Only digits and lowercase letters remain, which `from_str_radix`
        // takes as they are, without a sign:
        match i64::from_str_radix(input, 36) {
            Ok(0) => Err(ParseIdError::OutOfRange),
            Ok(_) if input.starts_with('0') => Err(ParseIdError::InvalidFormat),
            Ok(_) => Ok(Self(input.into())),
            Err(_) => Err(ParseIdError::OutOfRange),
        }
    }
}

#[test]
fn test_reddit_id_syntax() {
    use alloc::string::ToString;

    for input in ["6wfg", "5sryd", "1", "z", "10", "1y2p0ij32e8e7"] {
        let id: RedditId = input.parse().expect("valid ID");
        assert_eq!(id.as_str(), input);
        assert_eq!(id.to_string(), input);
        assert_eq!(RedditId::try_from(input), Ok(id.clone()));
        assert_eq!(RedditId::try_from(String::from(input)), Ok(id.clone()));
        assert_eq!(String::from(id), input);
    }
    for (input, error) in [
        ("", ParseIdError::Empty),
        ("0", ParseIdError::OutOfRange),
        ("00", ParseIdError::OutOfRange),
        ("06wfg", ParseIdError::InvalidFormat),
        ("1y2p0ij32e8e8", ParseIdError::OutOfRange),
        ("zzzzzzzzzzzzz", ParseIdError::OutOfRange),
        ("x".repeat(100).as_str(), ParseIdError::OutOfRange),
        ("6WFG", ParseIdError::InvalidCharacter('W')),
        ("t2_6wfg", ParseIdError::InvalidCharacter('_')),
        ("+6wfg", ParseIdError::InvalidCharacter('+')),
        ("-1", ParseIdError::InvalidCharacter('-')),
        (" 6wfg", ParseIdError::InvalidCharacter(' ')),
        ("6wfg\n", ParseIdError::InvalidCharacter('\n')),
        ("6wfé", ParseIdError::InvalidCharacter('é')),
    ] {
        assert_eq!(input.parse::<RedditId>(), Err(error), "{input:?}");
    }
}

#[test]
fn test_reddit_id_orders_as_text() {
    let z: RedditId = "z".parse().expect("valid ID");
    let ten: RedditId = "10".parse().expect("valid ID");
    assert!(ten < z);
}

#[cfg(feature = "serde")]
#[test]
fn test_reddit_id_serde_cannot_bypass_validation() {
    use serde::Deserialize;
    use serde::de::value::{Error, StringDeserializer};

    let id =
        RedditId::deserialize(StringDeserializer::<Error>::new("6wfg".into())).expect("valid ID");
    assert_eq!(id.as_str(), "6wfg");
    assert!(RedditId::deserialize(StringDeserializer::<Error>::new("t2_6wfg".into())).is_err());
}
