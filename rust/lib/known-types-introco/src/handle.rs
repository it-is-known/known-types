// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::validate_length;

/// An Intro.co handle (aka username) of an expert, as in `intro.co/{handle}`.
///
/// Contains 1–100 Unicode scalar values: a fallback, as Intro.co publishes no
/// rules for a handle, so only length is validated. Every handle observed has
/// 5–22 ASCII letters or digits, such as `KateLowry96`, but that may not hold
/// for all of them. An expert also has a numeric ID, which isn't a handle.
///
/// Spelling is preserved; equality, ordering, and hashing ignore ASCII case,
/// as Intro.co's lookups do: `katelowry96` finds the expert `KateLowry96`.
///
/// ```
/// use known_types_introco::IntrocoHandle;
///
/// let handle: IntrocoHandle = "KateLowry96".parse()?;
/// assert_eq!(handle.as_str(), "KateLowry96");
/// assert_eq!(handle, "katelowry96".parse::<IntrocoHandle>()?);
/// # Ok::<(), known_types_introco::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `IntrocoHandle`.
#[derive(AsRef, Clone, Debug, Display, Eq)]
pub struct IntrocoHandle(String);

known_types::impl_handle!(IntrocoHandle, 1, 100, "IntrocoHandle");
known_types::impl_handle_comparison!(IntrocoHandle);

impl IntrocoHandle {
    fn comparison_key(&self) -> unicase::Ascii<&str> {
        unicase::Ascii::new(self.as_str())
    }
}

impl FromStr for IntrocoHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        Ok(Self(input.into()))
    }
}

#[test]
fn test_introco_fallback_bounds() {
    let input = "É".repeat(100);
    assert_eq!(
        input
            .parse::<IntrocoHandle>()
            .expect("valid handle")
            .as_str(),
        input
    );
    assert!("É".repeat(101).parse::<IntrocoHandle>().is_err());
    assert!("".parse::<IntrocoHandle>().is_err());
}
