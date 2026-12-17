// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A Facebook handle (aka username) of a profile or a page.
///
/// Contains 5–50 ASCII letters, digits, or periods, at least one of them a
/// letter or digit. Facebook's help page states the characters and the
/// minimum of 5 characters, and doesn't say that periods don't count toward
/// it, so they do here. It states no maximum: the 50 comes from third-party
/// summaries, and no longer handle is known. The generic terms and domain
/// extensions (e.g., `.com` or `.de`) that Facebook bans in a new username
/// aren't checked, as older handles may have them.
///
/// Parsing drops one optional `@` and preserves spelling. Equality,
/// ordering, and hashing ignore case and periods, as Facebook does:
/// `johnsmith55`, `John.Smith55`, and `john.smith.55` are one username.
///
/// See [custom usernames][help].
///
/// ```
/// use known_types_facebook::FacebookHandle;
///
/// let dotted: FacebookHandle = "@Alice.Smith".parse()?;
/// assert_eq!(dotted.as_str(), "Alice.Smith");
/// assert_eq!(dotted, "alicesmith".parse::<FacebookHandle>()?);
/// assert!("j.doe".parse::<FacebookHandle>().is_ok());
/// # Ok::<(), known_types_facebook::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `FacebookHandle`.
///
/// [help]: https://www.facebook.com/help/105399436216001
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct FacebookHandle(String);

known_types::impl_handle!(FacebookHandle, 5, 50, "FacebookHandle");
known_types::impl_handle_comparison!(FacebookHandle);

impl FacebookHandle {
    fn comparison_key(&self) -> unicase::Ascii<String> {
        unicase::Ascii::new(self.0.replace('.', ""))
    }
}

impl FromStr for FacebookHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').unwrap_or(input);
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, ".")?;
        if !input.bytes().any(|c| c.is_ascii_alphanumeric()) {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input.into()))
    }
}

#[test]
fn test_facebook_handle_syntax_and_identity() {
    extern crate std;
    use std::collections::{BTreeSet, HashSet};

    let dotted: FacebookHandle = "@Alice.Smith".parse().expect("valid handle");
    let plain: FacebookHandle = "alicesmith".parse().expect("valid handle");
    assert_eq!(dotted.as_str(), "Alice.Smith");
    assert_eq!(dotted, plain);
    assert_eq!(HashSet::from([dotted.clone(), plain.clone()]).len(), 1);
    assert_eq!(BTreeSet::from([dotted, plain]).len(), 1);
    for input in ["j.doe", "a.b.c.d", "12345", "x".repeat(50).as_str()] {
        assert!(
            input.parse::<FacebookHandle>().is_ok(),
            "rejected {input:?}"
        );
    }
    for input in [
        "@",
        "@@Alice",
        "abcd",
        ".....",
        "x".repeat(51).as_str(),
        "Alice_Smith",
        "Alice-Smith",
        "Alice Smith",
        "Álice",
        "alice/",
        "alice\n",
    ] {
        assert!(
            input.parse::<FacebookHandle>().is_err(),
            "accepted {input:?}"
        );
    }
}
