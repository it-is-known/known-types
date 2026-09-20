# Known Types

## Scope and layout

- Stay inside this repository; do not inspect parent/sibling projects.
- Python and Rust serve different consumers. Their type inventories intentionally
  differ; do not synchronize them.
- `rust/`: Cargo workspace, crates in `lib/*`, edition 2024, MSRV 1.94.
  **Read `rust/AGENTS.md` before Rust work** for invariants, features, codegen,
  and verification. `known-types` is shared core; platform APIs use separate crates.
- `python/`: Python 3.10+, Pydantic 2.12+, `uv`; local interpreter pin is 3.13.
  Models live in `src/known_types/<provider>/`.
- `ruby/`: Ruby 3.2+ gem scaffold exposing `Known::Types`. `dart/` is empty.
  Several Rust/Python provider packages are also scaffolds; inspect exports.

## Python contracts

- Match upstream JSON field spelling, casing, types, and requiredness; preserve
  unknown-field tolerance (`extra="ignore"`). Avoid speculative validation.
- `T | None` without a default is required-but-nullable; `= None` permits omission.
  Collection defaults: `Field(default_factory=list)` or `Field(default_factory=dict)`.
- Preserve timestamp parsing and empty quote-chain normalization in
  `twitterapi/tweet.py`; use representative payloads when changing these rules.
- Export new models through their provider's `__init__.py`. Prefer provider-qualified
  imports: root wildcard exports collide on `User` and `Follower` and leak helpers.
  Do not expand root wildcard imports blindly. Preserve the `py.typed` marker.

## Checks

Run commands from the relevant language directory.

- Rust: use the feature-aware checks in `rust/AGENTS.md`.
- Python: `uv sync --locked`, then smoke-check implemented providers:
  `uv run --locked python -c 'from known_types import github, introco, linkupapi, luma, twitterapi'`.
  `tests/` is empty; no pytest, linter, or type checker is configured. For model
  behavior changes, add payload regressions covering missing/null fields, nested
  data, timestamps, and ignored extras; verify serialization as well as validation.
- Ruby: `ruby -Ilib -rknown-types -rknown/types -e 'abort unless defined?(Known::Types)'`.
  RSpec is declared but `spec/` has no tests. Empty test runs are not coverage.

## Documentation and releases

- Document every public symbol in rustdoc, Python docstrings, or Ruby YARD comments,
  with contracts, examples, and upstream references. README additions need exceptional
  value; prefer correcting or shortening existing text.
- Versions are ecosystem-specific: Rust uses `rust/Cargo.toml` plus root `VERSION`,
  Python uses `python/pyproject.toml`, Ruby uses `ruby/VERSION`. Regenerate affected
  lockfiles with their package manager; avoid unrelated version bumps.
- Record public behavior changes in the relevant changelog. In both `rust/` and
  `python/`, `CHANGES.md` and `UNLICENSE` symlink to root files; preserve symlinks.
