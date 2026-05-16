# Contributing to Insight Forge

Thanks for your interest in contributing. Here's how to get started.

## Getting Started

1. Fork the repo and create your branch from `main`
2. Copy `.env.example` to `.env` and fill in your values
3. Run `cargo run` to verify everything builds
4. Make your changes

## Code Standards

- **No dead code.** If it's not used, delete it. No commented-out blocks, no `#[allow(dead_code)]`, no underscore-prefixed unused bindings hiding RAII guards.
- **Use `log::` macros, not `println!`.** Info/debug/error levels appropriately.
- **No hardcoded secrets or URLs.** Everything goes through environment variables.
- **Run `cargo clippy` and `cargo test`** before submitting a PR.
- **Keep commits atomic.** One logical change per commit.

## Pull Requests

- Describe what changed and why
- Reference any related issues
- Keep it focused. One PR = one feature or fix
- CI must pass (cross-platform builds)

## Security Issues

**Do not open a public issue.** Email adolfousier@gmail.com with details. See [SECURITY.md](SECURITY.md) for full policy.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
