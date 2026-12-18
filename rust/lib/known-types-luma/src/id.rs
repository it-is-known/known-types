// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
pub use known_types::id::ParseIdError;

/// The ID of a Luma user, such as `usr-WwivSefltvBKasR`.
///
/// Contains `usr-` and 15 ASCII letters or digits, as every user ID
/// observed does: some two million of them. Luma serves a user's profile at
/// their ID, as in `luma.com/user/usr-WwivSefltvBKasR`, which is also the
/// profile's only address while the user has no handle (see [`LumaHandle`]).
/// Luma's other IDs, such as those of events (`evt-`) and calendars (`cal-`),
/// aren't a user's, and this type doesn't take them.
///
/// Equality, ordering, and hashing compare the ID exactly, as its letters
/// are case-sensitive.
///
/// ```
/// use known_types_luma::LumaId;
///
/// let id: LumaId = "usr-WwivSefltvBKasR".parse()?;
/// assert_eq!(id.as_str(), "usr-WwivSefltvBKasR");
/// assert_ne!(id, "usr-wwivsefltvbkasr".parse::<LumaId>()?);
/// assert!("evt-WwivSefltvBKasR".parse::<LumaId>().is_err());
/// assert!("openai".parse::<LumaId>().is_err());
/// # Ok::<(), known_types_luma::ParseIdError>(())
/// ```
///
/// See the [shared ID contract](known_types::id) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `LumaId`.
///
/// [`LumaHandle`]: crate::LumaHandle
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LumaId(String);

known_types::impl_text_id!(LumaId, "LumaId");

impl LumaId {
    /// The prefix of every user ID.
    pub const PREFIX: &str = "usr-";
    /// The number of letters or digits after the prefix.
    pub const SUFFIX_LENGTH: usize = 15;
}

impl FromStr for LumaId {
    type Err = ParseIdError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        if input.is_empty() {
            return Err(ParseIdError::Empty);
        }
        let Some(suffix) = input.strip_prefix(Self::PREFIX) else {
            return Err(ParseIdError::InvalidFormat);
        };
        if let Some(c) = suffix.chars().find(|c| !c.is_ascii_alphanumeric()) {
            return Err(ParseIdError::InvalidCharacter(c));
        }
        if suffix.len() != Self::SUFFIX_LENGTH {
            return Err(ParseIdError::InvalidFormat);
        }
        Ok(Self(input.into()))
    }
}

#[test]
fn test_luma_id_syntax() {
    use alloc::string::ToString;

    for input in [
        "usr-WwivSefltvBKasR",
        "usr-000000000000000",
        "usr-ZZZZZZZZZZZZZZZ",
    ] {
        let id: LumaId = input.parse().expect("valid ID");
        assert_eq!(id.as_str(), input);
        assert_eq!(id.to_string(), input);
        assert_eq!(LumaId::try_from(input), Ok(id.clone()));
        assert_eq!(LumaId::try_from(String::from(input)), Ok(id.clone()));
        assert_eq!(String::from(id), input);
    }
    for (input, error) in [
        ("", ParseIdError::Empty),
        ("openai", ParseIdError::InvalidFormat),
        ("usr-", ParseIdError::InvalidFormat),
        ("usr-WwivSefltvBKas", ParseIdError::InvalidFormat),
        ("usr-WwivSefltvBKasRx", ParseIdError::InvalidFormat),
        ("USR-WwivSefltvBKasR", ParseIdError::InvalidFormat),
        ("evt-WwivSefltvBKasR", ParseIdError::InvalidFormat),
        ("cal-WwivSefltvBKasR", ParseIdError::InvalidFormat),
        (" usr-WwivSefltvBKasR", ParseIdError::InvalidFormat),
        ("usr-WwivSefltvBKas_", ParseIdError::InvalidCharacter('_')),
        ("usr-WwivSefltvBKas-", ParseIdError::InvalidCharacter('-')),
        (
            "usr-WwivSefltvBKasR\n",
            ParseIdError::InvalidCharacter('\n'),
        ),
        ("usr-WwivSefltvBKasé", ParseIdError::InvalidCharacter('é')),
    ] {
        assert_eq!(input.parse::<LumaId>(), Err(error), "{input:?}");
    }
}

#[cfg(feature = "serde")]
#[test]
fn test_luma_id_serde_cannot_bypass_validation() {
    use serde::Deserialize;
    use serde::de::value::{Error, StringDeserializer};

    let id = LumaId::deserialize(StringDeserializer::<Error>::new(
        "usr-WwivSefltvBKasR".into(),
    ))
    .expect("valid ID");
    assert_eq!(id.as_str(), "usr-WwivSefltvBKasR");
    assert!(LumaId::deserialize(StringDeserializer::<Error>::new("openai".into())).is_err());
}
