# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-09-14

Initial release.

### Added

- Normalized `Trace` / `Step` model shared across all formats.
- Importers for OpenAI chat-completions, Anthropic Messages (including content
  blocks), and a native schema, with format auto-detection and NDJSON support.
- Normalization pass: JSON key canonicalization, whitespace handling, float
  rounding, metadata dropping, and hand-written maskers for UUIDs, ISO-8601
  timestamps, emails, long hex runs, and numbers (no regex dependency).
- Similarity metrics: Sørensen–Dice text similarity and recursive structural
  similarity for JSON arguments.
- Alignment engine: Wagner–Fischer edit distance with a semantic substitution
  cost, producing an equal/change/insert/delete edit script, a first-divergence
  pointer, an overall similarity score, and nested field-level diffs (inline
  word diff for text, JSON-path diff for arguments).
- Reporters: colored human output with context folding, one-line summary, and
  machine-readable JSON.
- `veer` CLI with `diff` and `show` subcommands, config files (TOML/JSON),
  quick maskers, `--check` for CI, and TTY-aware color.
- Library API (`veer::diff`, `veer::diff_normalized`) usable without the CLI
  dependencies.
- Benchmarks, integration tests, and CI.

[Unreleased]: https://github.com/zaydmulani09/veer/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/zaydmulani09/veer/releases/tag/v0.1.0
