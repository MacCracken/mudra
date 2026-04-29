# Contributing to Mudra

Thank you for your interest in contributing to Mudra.

## Getting Started

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt`, `cargo clippy --all-features --all-targets -- -D warnings`, and `cargo test`
5. Submit a pull request

## Guidelines

- All public types must implement `Serialize` and `Deserialize`
- Use `#[non_exhaustive]` on all public enums
- Use `#[must_use]` on all pure functions
- Zero `unwrap`/`panic` in library code
- Every new type needs a serde roundtrip test

## License

By contributing, you agree that your contributions will be licensed under GPL-3.0-only.
