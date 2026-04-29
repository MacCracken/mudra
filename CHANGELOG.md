# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-04-03

### Added

- `AssetId` — namespaced asset identity (namespace:name)
- `AssetDefinition` — asset behavior properties (decimals, mintable, burnable)
- `Token` — a specific amount of a specific asset
- `Amount` — non-negative quantity (u64-backed)
- `AccountId` — UUID-based account identity with optional label
- `MudraError` — error types for negative amounts, missing assets, insufficient balance
- Serde roundtrip support for all types
- Initial test suite
