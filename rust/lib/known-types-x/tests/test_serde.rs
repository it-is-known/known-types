// This is free and unencumbered software released into the public domain.

#![cfg(all(feature = "alloc", feature = "serde"))]

use known_types_x::{XHandle, XId};

#[test]
fn test_serde_validates_and_preserves_case() {
    let handle: XHandle = serde_json::from_str(r#""@PlayItAgainSam""#).expect("valid handle");
    assert_eq!(handle.as_str(), "PlayItAgainSam");
    let encoded = serde_json::to_string(&handle).expect("serialize handle");
    assert_eq!(encoded, r#""PlayItAgainSam""#);
    assert_eq!(
        serde_json::from_str::<XHandle>(&encoded)
            .expect("valid handle")
            .as_str(),
        handle.as_str()
    );

    for input in [
        "",
        "@",
        "@@alice",
        "alice smith",
        "álîce",
        "a".repeat(21).as_str(),
    ] {
        let json = serde_json::to_string(input).expect("serialize string");
        assert!(
            serde_json::from_str::<XHandle>(&json).is_err(),
            "accepted {input:?}"
        );
    }
    for json in ["null", "42", "true", "[]", "{}"] {
        assert!(serde_json::from_str::<XHandle>(json).is_err());
    }
}

#[test]
fn test_serde_takes_an_id_as_an_integer_or_its_digits() {
    let jack: XId = serde_json::from_str("12").expect("valid ID");
    assert_eq!(jack.get(), 12);
    assert_eq!(serde_json::from_str::<XId>(r#""12""#).ok(), Some(jack));
    assert_eq!(serde_json::to_string(&jack).expect("serialize ID"), "12");
    let largest: XId = serde_json::from_str(r#""9223372036854775807""#).expect("valid ID");
    assert_eq!(largest.get(), i64::MAX);
    assert_eq!(
        serde_json::to_string(&largest).expect("serialize ID"),
        "9223372036854775807"
    );

    for json in [
        "0",
        "-12",
        "12.0",
        "12.5",
        "9223372036854775808",
        "18446744073709551616",
        r#""""#,
        r#""0""#,
        r#""012""#,
        r#""-12""#,
        r#""12 ""#,
        r#""1e3""#,
        "null",
        "true",
        "[12]",
        "{}",
    ] {
        assert!(
            serde_json::from_str::<XId>(json).is_err(),
            "accepted {json}"
        );
    }
}
