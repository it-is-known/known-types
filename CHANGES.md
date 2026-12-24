# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.2.2 - 2026-12-20
### Added
- `XKey`, `GithubKey`, `InstagramKey`, `LinkedinKey`, `LumaKey`, and
  `TelegramKey`, which name an account by its handle, its ID, or both, in
  which case the ID wins. Each is an enum of those three, so none is
  empty. With Serde, a key is an object of a `handle`, an `id`, or both,
  and with GraphQL, an input object, such as `input XKey`.
- `known_types::key`, which documents what these key types share.
- The integer ID types convert from every primitive integer type, from
  `i8` to `i128`, `u8` to `u128`, `isize`, and `usize`, and from
  `NonZeroI64` and `NonZeroU64`, failing for zero, a negative, or more
  than `i64::MAX`. They convert to `i128`, `u128`, `NonZeroI64`, and
  `NonZeroU64` too, beside `i64` and `u64`, and to a narrower type, for an
  ID that fits it.
- `known_types::id::positive` and `positive_from`, which validate an
  integer ID as the `NonZeroI64` that the types keep.
- `known-types-reddit`, published on 2026-12-23, with `RedditHandle`,
  which takes 3–20 ASCII letters, digits, underscores, or hyphens, as
  Reddit's signup does, and compares handles ignoring ASCII case, as
  Reddit's lookups do; `RedditId`, an account's ID in base 36, such as
  `6wfg`, which takes lowercase letters and digits without a leading
  zero, from `1` to `i64::MAX`; and `RedditKey`. Each has the
  integrations of the other platforms' types.

### Changed
- With Serde, a human-readable format, such as JSON, may give an integer
  ID as a string of its digits, as X's API does, and as GraphQL already
  took one; a binary format still gives an integer.
- An integer ID keeps a `NonZeroI64`, so that an `Option` of one takes no
  more space than the ID. The macro that defines the ID types changes to
  match, so each platform crate requires the same version of
  `known-types`.

## 0.2.1 - 2026-12-18
### Added
- `XId`, `GithubId`, `InstagramId`, `LinkedinId`, and `TelegramId`, the
  positive integers that these platforms give accounts, and `LumaId`, the
  `usr-` ID of a Luma user. Each validates whatever it parses or decodes,
  with the integrations that handles have: Serde, GraphQL, and SQLx.
- `known_types::id`, which documents what these ID types share, and has
  their error, `ParseIdError`.

## 0.2.0 - 2026-12-17
### Changed
- `LumaHandle` takes 3–15 ASCII letters, digits, or underscores, as Luma's
  help center says, instead of any 1–100 characters, and compares handles
  ignoring ASCII case, as Luma does. A `usr-` ID isn't a handle.
- `LocalaiHandle` takes 1–48 letters or numbers, in runs joined by single
  hyphens, as local.ai's claim page checks, instead of any 1–100
  characters, and normalizes handles to lowercase, as local.ai does.
- `IntrocoHandle` compares handles ignoring ASCII case, as Intro.co does.
- `TelegramHandle` rejects two underscores in a row, as Telegram's TDLib
  does.
- `WhatsappHandle` rejects every domain ending that Meta lists, such as
  `.org` and `.edu`, not only `.com` and `.net`.
- `MIN_LENGTH` and `MAX_LENGTH` change to match: 3–15 for Luma, 1–48 for
  local.ai, and 1–32 for Telegram.
- Each handle type's docs cite the sources of its rules, and say which of
  the platform's rules apply only to a new handle, and so aren't checked.

### Fixed
- `GithubHandle` admits legacy handles that end in a hyphen or have two in
  a row, such as `Nek-` and `foo--bar`.
- `TelegramHandle` admits handles of 1–3 characters, such as that of
  Telegram's own `@gif` bot, as TDLib does.
- `WhatsappHandle` admits handles that start with a digit or an
  underscore, as Meta requires a letter anywhere, not first.
- `FacebookHandle` counts periods toward its 5-character minimum, so that
  handles such as `j.doe` parse.
- Each platform crate requires the same version of `known-types`, whose
  handle helpers it uses: those of 0.1.5 required 0.1.4, which has none.

## 0.1.5 - 2026-09-13
### Changed
- Validate all social handles with upstream-specific constraints and 1–100
  fallback length bounds. Replace `From` conversions with fallible `TryFrom`.
- Keep legacy handle lengths representable: X accepts up to 20 characters for
  existing Twitter accounts while documenting the current 15-character limit.
- Normalize displayed `@` prefixes and lowercase-only usernames; preserve
  spelling for case-preserving upstreams while comparing, ordering, and hashing
  case-insensitively.
- Validate LinkedIn handles after strict UTF-8 percent-decoding.
- Apply handle validation to Serde, GraphQL scalars/cursors, and SQLx decoding.

## 0.1.4 - 2026-09-13

## 0.1.3 - 2026-09-12

## 0.1.2 - 2026-09-12

## 0.1.1 - 2026-09-12

## 0.1.0 - 2025-05-09

## 0.0.0 - 2025-05-08
