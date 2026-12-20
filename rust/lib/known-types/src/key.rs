// This is free and unencumbered software released into the public domain.

//! The shared contract of the keys that name an account by its handle, its
//! ID, or both.
//!
//! A platform crate that has both a handle type and an ID type has a key type
//! too, such as [`XKey`] beside `XHandle` and `XId`. It names an account by
//! its handle, its ID, or both, in which case the ID wins, as the ID stays
//! with the account when its handle changes. A key is an `enum` of those
//! three, so there is no key of neither: no constructor or decoder can give
//! one, and nothing that takes a key has to check for one.
//!
//! A key requires `alloc`, as its handle does. It is constructed:
//!
//! - `From` a handle, an ID, or a pair of the two;
//! - with `new()`, from an optional handle and an optional ID, which gives
//!   `None` if both are absent;
//! - with its variants: `Handle`, `Id`, and `Both { handle, id }`.
//!
//! `handle()` and `id()` borrow what the key has, and `into_parts()` gives
//! it. Equality and hashing compare the variant, then its handle and its ID
//! as their own types do, so a key by an ID alone isn't equal to one by both
//! that ID and a handle, even though both name the same account.
//!
//! See [`XKey`] for an example.
//!
//! # Integrations
//!
//! Keys support these features of the handle and ID types, and validate
//! whatever they decode:
//!
//! Feature | Behavior
//! --- | ---
//! `serde` | An object of a `handle`, an `id`, or both, such as `{"handle": "jack"}`, as the handle and the ID take them. Decoding fails for an object of neither, a field that is `null`, or a field of another name.
//! `async-graphql` | An input object named for the type, such as `input XKey { handle: XHandle, id: XId }`, which fails to parse with neither. A key is input only, as GraphQL won't give an input object and an output object the same name; an output has the handle and the ID as fields of their own.
//!
//! [`XKey`]: https://docs.rs/known-types-x/latest/known_types_x/enum.XKey.html

/// What a key without a handle or an ID fails to decode with.
pub const NO_KEY: &str = "expected a handle, an ID, or both";

// Kept in one place, so that every key decodes alike, and none of neither.
// Feature gates are evaluated in the invoking crate, which defines the key as
// an enum of `Handle($handle)`, `Id($id)`, and `Both { handle, id }`. The last
// two arguments are a valid handle and ID, for the tests.
#[doc(hidden)]
#[macro_export]
macro_rules! impl_key {
    ($key:ident, $handle:ident, $id:ident, $name:literal, $example_handle:literal, $example_id:literal) => {
        impl $key {
            /// Returns the key of an account by `handle`, `id`, or both, or
            /// `None` if both are absent.
            #[must_use]
            pub fn new(handle: Option<$handle>, id: Option<$id>) -> Option<Self> {
                match (handle, id) {
                    (Some(handle), Some(id)) => Some(Self::Both { handle, id }),
                    (Some(handle), None) => Some(Self::Handle(handle)),
                    (None, Some(id)) => Some(Self::Id(id)),
                    (None, None) => None,
                }
            }

            /// Returns the account's handle, if the key has it.
            #[must_use]
            pub fn handle(&self) -> Option<&$handle> {
                match self {
                    Self::Handle(handle) | Self::Both { handle, .. } => Some(handle),
                    Self::Id(_) => None,
                }
            }

            /// Returns the account's ID, if the key has it, which wins over
            /// its handle.
            #[must_use]
            pub fn id(&self) -> Option<&$id> {
                match self {
                    Self::Id(id) | Self::Both { id, .. } => Some(id),
                    Self::Handle(_) => None,
                }
            }

            /// Returns the account's handle and its ID, of which one at most
            /// is absent.
            #[must_use]
            pub fn into_parts(self) -> (Option<$handle>, Option<$id>) {
                match self {
                    Self::Handle(handle) => (Some(handle), None),
                    Self::Id(id) => (None, Some(id)),
                    Self::Both { handle, id } => (Some(handle), Some(id)),
                }
            }
        }

        impl From<$handle> for $key {
            fn from(handle: $handle) -> Self {
                Self::Handle(handle)
            }
        }

        impl From<$id> for $key {
            fn from(id: $id) -> Self {
                Self::Id(id)
            }
        }

        impl From<($handle, $id)> for $key {
            fn from((handle, id): ($handle, $id)) -> Self {
                Self::Both { handle, id }
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for $key {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeStruct;

                let (handle, id) = (self.handle(), self.id());
                let fields = usize::from(handle.is_some()) + usize::from(id.is_some());
                let mut state = serializer.serialize_struct($name, fields)?;
                match handle {
                    Some(handle) => state.serialize_field("handle", handle)?,
                    None => state.skip_field("handle")?,
                }
                match id {
                    Some(id) => state.serialize_field("id", id)?,
                    None => state.skip_field("id")?,
                }
                state.end()
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for $key {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                // A field may be absent, but not `null`.
                fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
                where
                    D: serde::Deserializer<'de>,
                    T: serde::Deserialize<'de>,
                {
                    T::deserialize(deserializer).map(Some)
                }

                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields, rename = $name)]
                struct Parts {
                    #[serde(default, deserialize_with = "present")]
                    handle: Option<$handle>,
                    #[serde(default, deserialize_with = "present")]
                    id: Option<$id>,
                }

                let parts = Parts::deserialize(deserializer)?;
                Self::new(parts.handle, parts.id)
                    .ok_or_else(|| serde::de::Error::custom($crate::key::NO_KEY))
            }
        }

        #[cfg(feature = "async-graphql")]
        const _: () = {
            /// An account, by its handle, its ID, or both, in which case the
            /// ID wins.
            #[derive(async_graphql::InputObject)]
            #[graphql(name = $name)]
            struct Parts {
                /// The account's handle.
                handle: Option<$handle>,
                /// The account's ID, which wins over its handle.
                id: Option<$id>,
            }

            impl async_graphql::InputType for $key {
                type RawValueType = Self;

                fn type_name() -> alloc::borrow::Cow<'static, str> {
                    <Parts as async_graphql::InputType>::type_name()
                }

                fn create_type_info(
                    registry: &mut async_graphql::registry::Registry,
                ) -> alloc::string::String {
                    <Parts as async_graphql::InputType>::create_type_info(registry)
                }

                fn parse(
                    value: Option<async_graphql::Value>,
                ) -> async_graphql::InputValueResult<Self> {
                    let parts = <Parts as async_graphql::InputType>::parse(value)
                        .map_err(async_graphql::InputValueError::propagate)?;
                    Self::new(parts.handle, parts.id)
                        .ok_or_else(|| async_graphql::InputValueError::custom($crate::key::NO_KEY))
                }

                fn to_value(&self) -> async_graphql::Value {
                    let (handle, id) = self.clone().into_parts();
                    <Parts as async_graphql::InputType>::to_value(&Parts { handle, id })
                }

                fn as_raw_value(&self) -> Option<&Self::RawValueType> {
                    Some(self)
                }
            }
        };

        #[cfg(test)]
        mod key_tests {
            extern crate alloc;

            use super::{$handle, $id, $key};
            #[allow(unused_imports)]
            use alloc::{format, string::String};

            fn parts() -> ($handle, $id) {
                let handle = $example_handle.parse().expect("valid handle");
                let id = $example_id.parse().expect("valid ID");
                (handle, id)
            }

            #[test]
            fn a_key_has_a_handle_an_id_or_both() {
                let (handle, id) = parts();
                assert_eq!($key::new(None, None), None);

                let key = $key::new(Some(handle.clone()), None).expect("a key");
                assert_eq!(key, $key::Handle(handle.clone()));
                assert_eq!(key, $key::from(handle.clone()));
                assert_eq!((key.handle(), key.id()), (Some(&handle), None));
                assert_eq!(key.into_parts(), (Some(handle.clone()), None));

                let key = $key::new(None, Some(id.clone())).expect("a key");
                assert_eq!(key, $key::Id(id.clone()));
                assert_eq!(key, $key::from(id.clone()));
                assert_eq!((key.handle(), key.id()), (None, Some(&id)));
                assert_eq!(key.into_parts(), (None, Some(id.clone())));

                let key = $key::new(Some(handle.clone()), Some(id.clone())).expect("a key");
                let both = $key::Both {
                    handle: handle.clone(),
                    id: id.clone(),
                };
                assert_eq!(key, both);
                assert_eq!(key, $key::from((handle.clone(), id.clone())));
                assert_eq!((key.handle(), key.id()), (Some(&handle), Some(&id)));
                assert_eq!(key.into_parts(), (Some(handle), Some(id.clone())));
                assert_ne!(both, $key::Id(id));
            }

            #[cfg(feature = "serde")]
            #[test]
            fn serde_takes_a_handle_an_id_or_both() {
                let (handle, id) = parts();
                let (h, i) = ($example_handle, $example_id);
                let decode = |json: String| serde_json::from_str::<$key>(&json);

                let key = decode(format!(r#"{{"handle": "{h}"}}"#)).expect("a key");
                assert_eq!(key, $key::Handle(handle.clone()));
                let key = decode(format!(r#"{{"id": "{i}"}}"#)).expect("a key");
                assert_eq!(key, $key::Id(id.clone()));
                let key = decode(format!(r#"{{"id": "{i}", "handle": "{h}"}}"#)).expect("a key");
                let both = $key::Both {
                    handle: handle.clone(),
                    id: id.clone(),
                };
                assert_eq!(key, both);

                for key in [$key::Handle(handle), $key::Id(id), both] {
                    let json = serde_json::to_string(&key).expect("encode a key");
                    assert_eq!(decode(json).ok(), Some(key));
                }
                for json in [
                    String::from("{}"),
                    String::from(r#"{"handle": null}"#),
                    String::from(r#"{"id": null}"#),
                    String::from(r#"{"handle": null, "id": null}"#),
                    format!(r#"{{"handle": "{h}", "id": null}}"#),
                    format!(r#"{{"handle": "{h}", "name": "{h}"}}"#),
                    format!(r#"{{"handle": " {h} !"}}"#),
                    String::from(r#"{"id": "0"}"#),
                    format!(r#""{h}""#),
                    String::from("null"),
                ] {
                    assert!(decode(json.clone()).is_err(), "accepted {json}");
                }
            }

            #[cfg(feature = "async-graphql")]
            #[test]
            fn graphql_takes_a_handle_an_id_or_both() {
                use async_graphql::{
                    EmptyMutation, EmptySubscription, InputType, Name, Object, Schema, Value,
                };

                fn object(fields: &[(&str, Value)]) -> Option<Value> {
                    let fields = fields.iter().cloned();
                    Some(Value::Object(
                        fields
                            .map(|(name, value)| (Name::new(name), value))
                            .collect(),
                    ))
                }

                let (handle, id) = parts();
                let h = || Value::String($example_handle.into());
                let i = || Value::String($example_id.into());
                let parse = <$key as InputType>::parse;

                assert_eq!(<$key as InputType>::type_name(), $name);
                assert_eq!(
                    parse(object(&[("handle", h())])).ok(),
                    Some($key::Handle(handle.clone()))
                );
                assert_eq!(
                    parse(object(&[("id", i())])).ok(),
                    Some($key::Id(id.clone()))
                );
                let both = $key::Both { handle, id };
                assert_eq!(
                    parse(object(&[("handle", h()), ("id", i())])).ok(),
                    Some(both.clone())
                );
                assert_eq!(parse(Some(both.to_value())).ok(), Some(both));
                for value in [
                    None,
                    Some(Value::Null),
                    object(&[]),
                    object(&[("handle", Value::Null), ("id", Value::Null)]),
                    object(&[("handle", Value::String(" ! ".into()))]),
                    object(&[("id", Value::String("0".into()))]),
                    Some(h()),
                ] {
                    assert!(parse(value.clone()).is_err(), "accepted {value:?}");
                }

                struct Query;

                #[Object]
                impl Query {
                    async fn has_id(&self, key: $key) -> bool {
                        key.id().is_some()
                    }
                }

                let sdl = Schema::new(Query, EmptyMutation, EmptySubscription).sdl();
                let input = format!("input {} {{", $name);
                assert!(sdl.contains(&input), "{sdl}");
                assert!(
                    sdl.contains(&format!("hasId(key: {}!): Boolean!", $name)),
                    "{sdl}"
                );
            }
        }
    };
}
