// This is free and unencumbered software released into the public domain.

#[cfg(not(feature = "alloc"))]
compile_error!("this module requires the 'alloc' feature");

use alloc::string::String;
use core::str::FromStr;
use derive_more::{AsRef, Display};
pub use known_types::handle::ParseHandleError;
use known_types::handle::{validate_ascii, validate_length};

/// A WhatsApp handle (aka username) of a user or a business.
///
/// Contains 3–35 ASCII letters, digits, periods, or underscores, with at
/// least one letter anywhere, no period first, last, or next to another, no
/// `www.` first, and no domain last: `.com`, `.org`, `.net`, `.int`, `.edu`,
/// `.gov`, `.mil`, `.arpa`, `.html`, `.htm`, `.txt`, or `.xml`, the endings
/// that Meta lists for business usernames, whose rules users' usernames have
/// followed since March 2026. Meta's list is given "for example", so it may
/// ban more. Usernames are new, with reservations opened in June 2026, so
/// there are no older handles to preserve.
///
/// Parsing drops one optional `@` and normalizes to lowercase, as WhatsApp
/// ignores case when it compares usernames. Periods and underscores still
/// count: `my.id` and `my_id` are distinct from `myid`.
///
/// See [business usernames][meta], [username format rules][help], and the
/// [usernames FAQ][faq].
///
/// ```
/// use known_types_whatsapp::WhatsappHandle;
///
/// let handle: WhatsappHandle = "@Dev__Arjun".parse()?;
/// assert_eq!(handle.as_str(), "dev__arjun");
/// assert_eq!("_1john".parse::<WhatsappHandle>()?.as_str(), "_1john");
/// assert!("www.alice".parse::<WhatsappHandle>().is_err());
/// assert!("12345".parse::<WhatsappHandle>().is_err());
/// # Ok::<(), known_types_whatsapp::ParseHandleError>(())
/// ```
///
/// See the [shared handle contract](known_types::handle) for conversion and
/// integration behavior. With `async-graphql`, the scalar is named `WhatsappHandle`.
///
/// [meta]: https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids
/// [help]: https://faq.whatsapp.com/2535820043482794/
/// [faq]: https://www.whatsapp.com/usernames-faq
#[derive(AsRef, Clone, Debug, Display, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WhatsappHandle(String);

/// The domains that a handle can't end with, as Meta lists them.
const DOMAINS: [&str; 12] = [
    ".com", ".org", ".net", ".int", ".edu", ".gov", ".mil", ".arpa", ".html", ".htm", ".txt",
    ".xml",
];

known_types::impl_handle!(WhatsappHandle, 3, 35, "WhatsappHandle");

impl FromStr for WhatsappHandle {
    type Err = ParseHandleError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.strip_prefix('@').unwrap_or(input);
        validate_length(input, Self::MIN_LENGTH, Self::MAX_LENGTH)?;
        validate_ascii(input, "._")?;
        let input = input.to_ascii_lowercase();
        if !input.bytes().any(|c| c.is_ascii_alphabetic())
            || input.starts_with('.')
            || input.ends_with('.')
            || input.contains("..")
            || input.starts_with("www.")
            || DOMAINS.iter().any(|domain| input.ends_with(domain))
        {
            return Err(ParseHandleError::InvalidFormat);
        }
        Ok(Self(input))
    }
}

#[test]
fn test_whatsapp_handle_syntax_and_normalization() {
    for (input, stored) in [
        ("@Alice.Smith_", "alice.smith_"),
        ("Abc", "abc"),
        ("Dev__Arjun", "dev__arjun"),
        ("1john", "1john"),
        ("_john", "_john"),
        ("123a", "123a"),
        ("alice.co", "alice.co"),
    ] {
        assert_eq!(
            input
                .parse::<WhatsappHandle>()
                .expect("valid handle")
                .as_str(),
            stored
        );
    }
    assert_eq!(
        "Alice".parse::<WhatsappHandle>(),
        "ALICE".parse::<WhatsappHandle>()
    );
    for input in [
        "@",
        "@@alice",
        "ab",
        "123",
        "1_2",
        "___",
        ".alice",
        "alice.",
        "al..ice",
        "alice-smith",
        "alice smith",
        "álîce",
        "www.alice",
        "WWW.ALICE",
        "alice.COM",
        "alice.net",
        "alice.org",
        "alice.edu",
        "alice.html",
        "alice.XML",
        "alice\n",
    ] {
        assert!(
            input.parse::<WhatsappHandle>().is_err(),
            "accepted {input:?}"
        );
    }
}
