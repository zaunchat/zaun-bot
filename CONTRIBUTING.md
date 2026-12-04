# Contributing

Thanks for helping. Zaun is alpha; interfaces still change.

1. **Discuss protocol changes first.** Anything a bot can do is a Zaun protocol command checked
   by the host. A new host function needs the matching command in the
   [zaun-community](https://github.com/zaunchat/zaun-community) specification.
2. **Run the checks** listed in [AGENTS.md](AGENTS.md#build-and-test) before opening a pull
   request: `cargo fmt`, clippy for the native and `wasm32-wasip2` targets, and the example
   builds.
3. **Keep the licence split.** Contributions to `wit/`, `crates/zaun-bot`, `sdk/` and
   `examples/` are dual-licensed MIT OR Apache-2.0; contributions to `crates/zbot` are
   AGPL-3.0-only. By contributing you agree to license your work that way.
4. **Docs with code.** A new capability, component or limit is documented in `docs/` in the same
   pull request.
5. **Security issues** (sandbox escapes, grant bypasses, signature problems) go privately to the
   maintainers, not to public issues.
