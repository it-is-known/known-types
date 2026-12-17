// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A Gravatar handle (aka username), as in `gravatar.com/{handle}`.
///
/// Gravatar shares WordPress.com usernames, and changing one changes the
/// other: 4–60 ASCII letters or digits, including at least one letter, as
/// WordPress's multisite validator, [`wpmu_validate_user_signup`][wpmu],
/// checks, and as the messages of WordPress.com's own form match. Its banned
/// names, such as `admin` or `www`, aren't checked. Whether some early
/// WordPress.com accounts break these rules isn't known.
///
/// Parsing normalizes to lowercase, as WordPress.com takes only lowercase
/// letters, and Gravatar resolves a handle in any case.
///
/// See [changing your profile URL][gravatar] and WordPress.com's own
/// [username validation][calypso].
///
/// ```
/// use known_types_gravatar::GravatarHandle;
///
/// let handle: GravatarHandle = "Alice123".parse()?;
/// assert_eq!(handle.as_str(), "alice123");
/// assert!("1234".parse::<GravatarHandle>().is_err());
/// # Ok::<(), known_types_gravatar::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `GravatarHandle`.
///
/// [wpmu]: https://developer.wordpress.org/reference/functions/wpmu_validate_user_signup/
/// [gravatar]: https://support.gravatar.com/custom-domains/change-your-profile-url/
/// [calypso]: https://github.com/Automattic/wp-calypso/blob/trunk/client/dashboard/account/profile/utils/username-validation.ts
#[derive(AsRef, Clone, Debug, Display, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GravatarHandle(String);

known_types::impl_handle!(GravatarHandle, 4, 60, "GravatarHandle");

impl FromStr for GravatarHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "")?;
        if !input.bytes().any(|c| c.is_ascii_alphabetic()) {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input.to_ascii_lowercase()))
    }
}

#[test]
fn test_gravatar_handle_syntax_and_normalization() {
    let handle: GravatarHandle = "Alice123".parse().expect("valid handle");
    assert_eq!(handle.as_str(), "alice123");
    assert_eq!(handle, "ALICE123".parse().expect("valid handle"));
    for input in [
        "abc",
        "1234",
        "@alice",
        "alice_smith",
        "alice-smith",
        "alice.smith",
        "alice smith",
        "álîce",
        "alice\n",
    ] {
        assert!(
            input.parse::<GravatarHandle>().is_err(),
            "accepted {input:?}"
        );
    }
}
