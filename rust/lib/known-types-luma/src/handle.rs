// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A Luma handle (aka username) of a user, as in `luma.com/user/{handle}`.
///
/// Contains 3–15 ASCII letters, digits, or underscores, as Luma's help center
/// states, and as every username observed does. Any user, with a username or
/// without one, can also be reached by their ID, as in
/// `luma.com/user/usr-{id}`, where `usr-` precedes 15 ASCII letters or
/// digits, but an ID isn't a handle: see [`LumaId`](crate::LumaId).
///
/// Spelling is preserved; equality, ordering, and hashing ignore ASCII case,
/// as Luma's lookups do: `LKSLOKESH` finds the user `Lkslokesh`.
///
/// See [managing your profile][help].
///
/// ```
/// use known_types_luma::LumaHandle;
///
/// let handle: LumaHandle = "Lkslokesh".parse()?;
/// assert_eq!(handle.as_str(), "Lkslokesh");
/// assert_eq!(handle, "LKSLOKESH".parse::<LumaHandle>()?);
/// assert!("usr-bUg0CwtIAnhfk1i".parse::<LumaHandle>().is_err());
/// # Ok::<(), known_types_luma::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `LumaHandle`.
///
/// [help]: https://help.luma.com/p/managing-your-profile
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct LumaHandle(String);

known_types::impl_handle!(LumaHandle, 3, 15, "LumaHandle");
known_types::impl_handle_comparison!(LumaHandle);

impl LumaHandle {
    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for LumaHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "_")?;
        Ok(Self(input.into()))
    }
}

#[test]
fn test_luma_handle_syntax() {
    for input in [
        "abc",
        "Lkslokesh",
        "a_1",
        "___",
        "123",
        "x".repeat(15).as_str(),
    ] {
        assert_eq!(
            input.parse::<LumaHandle>().expect("valid handle").as_str(),
            input
        );
    }
    for input in [
        "ab",
        "x".repeat(16).as_str(),
        "usr-bUg0CwtIAnhfk1i",
        "@alice",
        "a-b",
        "a.b",
        "a b",
        "Élodie",
        "alice\n",
    ] {
        assert!(input.parse::<LumaHandle>().is_err(), "accepted {input:?}");
    }
}
