# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased
### Changed
- Admit legacy GitHub handles that end in a hyphen or have two in a row,
  as older accounts such as `Nek-` and `foo--bar` do.
- Admit Telegram handles of 1–3 characters, such as Telegram's own `@gif`
  bot, and reject two underscores in a row, as Telegram's TDLib does.
- Admit WhatsApp handles that start with a digit or an underscore, as Meta
  requires a letter anywhere, not first, and reject all the domain endings
  that Meta lists, such as `.org` and `.edu`.
- Count periods toward the 5 characters of a Facebook handle, such as
  `j.doe`, as Facebook's help page doesn't exclude them.
- Check Luma handles by Luma's documented rule, 3–15 ASCII letters, digits,
  or underscores, instead of the 1–100 fallback, and compare them ignoring
  ASCII case, as Luma does.
- Check local.ai handles as local.ai's claim page does, 1–48 letters or
  numbers in runs joined by single hyphens, instead of the 1–100 fallback,
  and normalize them to lowercase, as local.ai does.
- Compare Intro.co handles ignoring ASCII case, as Intro.co does.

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
