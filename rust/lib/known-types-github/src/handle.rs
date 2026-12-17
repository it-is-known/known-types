// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A GitHub handle (aka username) of a user or an organization, which share
/// one namespace.
///
/// Contains 1–39 ASCII letters, digits, or hyphens, and doesn't start with a
/// hyphen. GitHub's signup form also bans a hyphen at the end or next to
/// another, but older accounts have them and still resolve, such as the user
/// [`Nek-`] (created in 2011) and the organization [`foo--bar`] (2014), so
/// this type admits them. No account that starts with a hyphen is known.
/// Handles of digits alone, such as `123`, exist.
///
/// The handle of an Enterprise Managed User adds an `_` and its enterprise's
/// shortcode, 3–8 ASCII letters or digits, within the 39. With data residency
/// on GHE.com, GitHub cuts the limit for the part before the `_` to 30
/// characters, as a hidden shortcode is still appended, so the whole handle
/// stays within the 39 that this type checks.
///
/// Parsing drops one optional `@` and preserves spelling; equality, ordering,
/// and hashing ignore ASCII case, as GitHub's lookups do.
///
/// See [username considerations for external authentication][emu].
///
/// ```
/// use known_types_github::GithubHandle;
///
/// let managed: GithubHandle = "@The-Octocat_octo".parse()?;
/// assert_eq!(managed.as_str(), "The-Octocat_octo");
/// let legacy: GithubHandle = "foo--bar".parse()?;
/// assert_eq!(legacy.as_str(), "foo--bar");
/// assert!("-octocat".parse::<GithubHandle>().is_err());
/// # Ok::<(), known_types_github::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `GithubHandle`.
///
/// [`Nek-`]: https://api.github.com/users/Nek-
/// [`foo--bar`]: https://api.github.com/users/foo--bar
/// [emu]: https://docs.github.com/en/enterprise-cloud@latest/admin/managing-iam/iam-configuration-reference/username-considerations-for-external-authentication
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct GithubHandle(String);

known_types::impl_handle!(GithubHandle, 1, 39, "GithubHandle");
known_types::impl_handle_comparison!(GithubHandle);

impl GithubHandle {
    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for GithubHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').unwrap_or(input);
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        let name = match input.split_once('_') {
            Some((name, shortcode)) => {
                validate_length(shortcode, 3, 8)?;
                validate_ascii(shortcode, "")?;
                name
            }
            None => input,
        };
        validate_ascii(name, "-")?;
        if name.is_empty() || name.starts_with('-') {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input.into()))
    }
}

#[test]
fn test_github_handle_syntax() {
    for (input, stored) in [
        ("@Octo-Cat", "Octo-Cat"),
        ("a", "a"),
        ("123", "123"),
        ("@The-Octocat_octo", "The-Octocat_octo"),
        ("octo_admin", "octo_admin"),
        ("Nek-", "Nek-"),
        ("foo--bar", "foo--bar"),
        ("octo-_abc", "octo-_abc"),
    ] {
        assert_eq!(
            input
                .parse::<GithubHandle>()
                .expect("valid handle")
                .as_str(),
            stored
        );
    }
    for input in [
        "@",
        "@@Octocat",
        "-octocat",
        "-",
        "-_abc",
        "octo.cat",
        "octo cat",
        "octöcat",
        "_octo",
        "octo_",
        "octo_ab",
        "octo_abcdefghi",
        "octo_abc_def",
        "octo_ab-c",
        "octocat\n",
    ] {
        assert!(input.parse::<GithubHandle>().is_err(), "accepted {input:?}");
    }
}
