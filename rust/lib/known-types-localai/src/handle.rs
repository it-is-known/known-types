// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::validate_length;

/// A local.ai handle (aka username) of an individual or an organization, as
/// in `local.ai/{handle}`.
///
/// Contains 1–48 Unicode letters or numbers, as [`char::is_alphanumeric`]
/// tells them, in runs joined by single hyphens, with no hyphen first or
/// last. local.ai documents no rules, but its claim page checks a name so: it
/// trims it, applies NFKC, lowercases it, then requires 48 characters at most
/// and `^[\p{L}\p{N}]+(?:-[\p{L}\p{N}]+)*$`. The letters here also include the
/// combining marks that Unicode deems alphabetic, such as the vowel signs in
/// `हिंदी`, and a few symbols, such as `Ⓐ`, which `\p{L}` doesn't. The names
/// that the page reserves, such as `about` or `api`, aren't checked.
///
/// See the [claim page][claim], whose script holds these checks.
///
/// Parsing normalizes to lowercase, as local.ai redirects a handle in other
/// cases to its lowercase form. It doesn't apply NFKC, so a handle in another
/// normalization form doesn't equal its NFKC form.
///
/// ```
/// use known_types_localai::LocalaiHandle;
///
/// let handle: LocalaiHandle = "ExoLabs".parse()?;
/// assert_eq!(handle.as_str(), "exolabs");
/// assert_eq!("Élodie-2".parse::<LocalaiHandle>()?.as_str(), "élodie-2");
/// assert!("exo--labs".parse::<LocalaiHandle>().is_err());
/// assert!("exo_labs".parse::<LocalaiHandle>().is_err());
/// # Ok::<(), known_types_localai::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `LocalaiHandle`.
///
/// [claim]: https://local.ai/access?mode=claim
#[derive(AsRef, Clone, Debug, Display, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocalaiHandle(String);

known_types::impl_handle!(LocalaiHandle, 1, 48, "LocalaiHandle");

impl FromStr for LocalaiHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.to_lowercase();
        validate_length(&input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        if input
            .split('-')
            .any(|run| run.is_empty() || !run.chars().all(char::is_alphanumeric))
        {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input))
    }
}

#[test]
fn test_localai_handle_syntax_and_normalization() {
    for (input, stored) in [
        ("exo", "exo"),
        ("ExoLabs", "exolabs"),
        ("a", "a"),
        ("42", "42"),
        ("jean-luc-2", "jean-luc-2"),
        ("Élodie", "élodie"),
        ("東京", "東京"),
        ("हिंदी", "हिंदी"),
    ] {
        assert_eq!(
            input
                .parse::<LocalaiHandle>()
                .expect("valid handle")
                .as_str(),
            stored
        );
    }
    let input = "É".repeat(48);
    assert_eq!(
        input
            .parse::<LocalaiHandle>()
            .expect("valid handle")
            .as_str(),
        "é".repeat(48)
    );
    assert_eq!(
        "Alice".parse::<LocalaiHandle>(),
        "alice".parse::<LocalaiHandle>()
    );
    for input in [
        "",
        "-",
        "-exo",
        "exo-",
        "exo--labs",
        "exo_labs",
        "_next",
        "exo.labs",
        "exo labs",
        "@exo",
        "abe\u{301}",
        "İ",
        "exo\n",
        "É".repeat(49).as_str(),
    ] {
        assert!(
            input.parse::<LocalaiHandle>().is_err(),
            "accepted {input:?}"
        );
    }
}
