# AGENTS.md — instructions for AI coding agents

This repository holds the **interface, SDKs and tooling for Zaun bots**: WebAssembly components
that a community's own `zaun-host` runs in a sandbox (design: ADR-0019 in
[zaun-community](https://github.com/zaunchat/zaun-community); wire rules: its specification
§4.9, §8.13, §8.14). Read this file before changing anything.

## Repository map

| Path | What | Licence |
|---|---|---|
| `wit/types.wit` | every shared type (components, commands, interactions, messages, events) | MIT OR Apache-2.0 |
| `wit/host.wit` | host interfaces (`messages`, `interactions`, `commands`, `dms`, `community`, `channels`, `storage`, `http`, `timers`, `voice`, `audio`, `log`, `presence`, `audit`; from 1.1.0 `roles`, `voice-moderation`, `automod`, `invites`, `attachments`, `reactions`, `search`, `community-settings`, `access`, `presences`, `expressions`) and the worlds: `bot` (what hosts bind) and `bot-sdk` (`bot` plus the optional `event-members` export, what the SDKs build) | MIT OR Apache-2.0 |
| `crates/zaun-bot/` | Rust SDK. The API is the object layer: `EventHandler` (`handler/`; every one is a `Bot` through `handler/bridge.rs`), `Context` (`events.rs`), the `Interaction` objects (`interaction/`), methods on the WIT records (`objects.rs`, `channel_object.rs`, `message_object.rs`, `member_object.rs`, `role_*.rs`, `channel_overrides.rs`), `Community` and the managers (`managers/`), the `Create*` builders, `Cache`; see `docs/objects.md`. Routes: `framework` (`Router`, `App`, `Framework: EventHandler`). Helpers (`Permissions`, `markdown`, `text`, `duration`, `time`, `Rng`, `custom_id`, `kv::Store`, `Scheduler`, `Pages`; `docs/sdk-helpers.md`). Low level: `raw` (every WIT interface, only there), the `Bot` trait, `InteractionContext`, `bindings` (generated). The SDK's own code reaches the host through `host.rs`: the WIT imports in a component, the fake host of `testing/` natively | MIT OR Apache-2.0 |
| `crates/zbot/` | CLI: `new`, `build`, `pack`, `inspect`, `dev` (runs the `zaun-host dev` binary as a child process, never links it), `keygen`, `sign`, `verify`, `check`, `release`, `submit` | AGPL-3.0-only |
| `sdk/js/` | TypeScript SDK `@zaun/bot`: `src/generated/` (WIT declarations, generated), builders; the `Client` in `src/client/` (events carrying objects, structures, managers, interaction classes, `Promise`-returning calls; `client.commands` with sub-commands and guards, `client.components`, `client.modals`, `UserError`; `docs/objects.md`); the same helpers as the Rust SDK (`permissions.ts`, `format.ts`, `time.ts`, `rng.ts`, `custom-id.ts`, `store.ts`, `pages.ts`, `guards.ts`, `seen.ts`); `@zaun/bot/raw` (`src/raw.ts`, only there) has every typed wrapper over the host's functions, taking and returning plain records | MIT OR Apache-2.0 |
| `package.json` | npm workspace: `sdk/js` and `examples/ts/*` (one lockfile) | — |
| `examples/rust/*` | example bots, each with a `zaun-bot.toml` (`word-filter` reviews posts, Rust only) | MIT OR Apache-2.0 |
| `examples/ts/*` | the same six bots in TypeScript (ping, poll-buttons, feedback-modal, music, welcome-dm, word-filter), each `export default client` | MIT OR Apache-2.0 |
| `docs/` | user documentation | — |

## Build and test

```sh
export PATH="$HOME/.cargo/bin:$PATH"            # toolchain pinned by rust-toolchain.toml
cargo fmt --all --check
cargo clippy -p zbot --all-targets -- -D warnings
cargo test -p zbot
cargo test -p zaun-bot --all-features             # the SDK's helpers and framework, natively
cargo clippy -p zaun-bot -p example-ping -p example-poll-buttons -p example-feedback-modal -p example-music -p example-welcome-dm -p example-word-filter \
  --target wasm32-wasip2 -- -D warnings
cargo build --release --target wasm32-wasip2 \
  -p example-ping -p example-poll-buttons -p example-feedback-modal -p example-music -p example-welcome-dm -p example-word-filter
cargo run -p zbot -- pack examples/rust/ping --unsigned -o /tmp/ping.zbot
cargo run -p zbot -- inspect /tmp/ping.zbot
```

The examples only build for `wasm32-wasip2`; `zbot` is a native binary. The SDK crate also
builds natively for its tests (`crates/zaun-bot/tests/`). There the SDK's calls go through
`crate::host` to the fake host in `zaun_bot::testing` (it records each call and answers what
the test queued), so object methods, managers, interactions and `EventHandler` dispatch are
tested natively (`tests/fake_host.rs`, `tests/handler.rs`). The `zaun_bot::raw` modules stay
the real imports and are never called natively; test other helpers through their seams
(`kv::Memory`, `schedule::Timers`, `Router::on_error`, `Router::with_clock`). Internal code
calls `crate::host::<interface>`, never `crate::raw` (except `voice`, `audio`, `presence` and
`timers`, which have no fake yet); a host function the SDK calls needs its fake in
`src/testing/fake.rs` or `fake_admin.rs`. The `json` feature (serde
JSON for `kv::Store`) is the SDK's only optional dependency; keep the default build free of
new dependencies.

Helpers stay world-agnostic: they build on WIT types every world has (`u64` permissions,
`CommandData`, `Context`, `storage`, `timers`) and never need a WIT change. A permission bit
added to the protocol goes in both tables (`crates/zaun-bot/src/permissions/bits.rs`,
`sdk/js/src/permissions.ts`) and both tests' copies of the protocol table.

### zbot's git dependencies

`zbot` links `zaun-community-protocol` (git, `registry` branch of zaun-community) for the
package format and signatures, and `zaun-registry` (git, `main` of zaun-registry, without its
`net` feature, so no TLS stack) for key files, the registry's file formats and its checks. The
workspace `[patch]` tables build both from the local worktrees `../zaun-community-registry` and
`../zaun-registry`. Cargo still resolves the git sources once. Until both are pushed,
re-resolve `Cargo.lock` (for example after `cargo update`) by pointing the URLs at the local
clones:

```sh
CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=2 \
  GIT_CONFIG_KEY_0=url.$HOME/projects/zaun-community.insteadOf \
  GIT_CONFIG_VALUE_0=https://github.com/zaunchat/zaun-community \
  GIT_CONFIG_KEY_1=url.$HOME/projects/zaun-registry.insteadOf \
  GIT_CONFIG_VALUE_1=https://github.com/zaunchat/zaun-registry \
  cargo build -p zbot
```

Ordinary builds need nothing special once `Cargo.lock` exists.

**Unverified until pushed.** `Cargo.lock` was resolved against the local clones, at commits
that exist only locally. `cargo build --locked` on CI fails until the `registry` branch of
zaun-community and the zaun-registry repository are pushed. Then: re-resolve the lock against
GitHub, delete the `~/.cargo/git` checkouts the redirect created, and remove the `[patch]`
tables once the git dependencies resolve on their own.

`zbot` tests run the binary with its own `HOME` and `XDG_CONFIG_HOME` in a temporary directory
and without `ZBOT_SIGNING_KEY`, so they never touch a real key. Keep it that way.

TypeScript (Node 22+; esbuild and jco come from `node_modules`, `zbot build` never downloads):

```sh
npm ci                                  # the workspace: sdk/js + examples/ts/*
npm run types:check -w @zaun/bot        # src/generated matches `jco guest-types wit/`
npm run typecheck                       # the SDK and every example
npm test                                # builds sdk/js, unit tests with a mock host
ZAUN_TS_COMPONENT_TESTS=1 npm test      # + builds examples/ts/ping into a component and runs it
cargo run -p zbot -- build examples/ts/ping   # esbuild → jco componentize → target/bot.wasm
```

Unit tests import `sdk/js/dist` with `test/hooks.mjs`, which maps every `zaun:bot/*` import to
the recording mocks in `test/mocks/`. Only `src/wit.ts` imports `zaun:bot/*`; keep it that way.
The bot's JavaScript engine (StarlingMonkey) has no Unicode property escapes (`\p{…}`) and no
real timers between calls: don't use either in the SDK.

`scripts/check-imports.sh <component.wasm>...` (needs `wasm-tools`) fails when a component
imports anything a zaun-host does not provide: only `zaun:bot/*` and WASI `cli`, `io`,
`clocks`, `random`, `filesystem`. `cargo publish --dry-run -p zaun-bot --target wasm32-wasip2`
checks that the SDK crate packages on its own; its `wit/` is a symlink to the root `wit/`, and
must stay one.

## CI and releases

- `.github/workflows/ci.yml` (every push and pull request; its `changes` job skips what a
  change can't affect, prose runs nothing). Caching is on Cloudflare R2 only (bucket
  `zaunchat-ci-cache`, every object deleted 7 days after it was written), through the shared
  actions in `zaunchat/.github`: each Rust job restores a target directory of the dependencies
  alone (`r2-output-cache`, exact key over `Cargo.lock`, the manifests, `rust-toolchain.toml`
  and `ci.yml`, so editing `ci.yml` makes the next run cold), falling back to sccache
  (`rust-cache-r2`); the example components and TS example builds are cached by a hash of
  their exact inputs. No job uses GitHub's cache. Jobs: fmt;
  clippy (zbot native, SDK and examples for wasm32-wasip2); `zbot` tests on Linux x86_64 and
  aarch64 and Windows (macOS is skipped for now);
  example components built, validated, import-checked, packed and inspected (uploaded as the
  `example-bots` artifact); the WIT parses; the SDK publishes dry-run; `jco types` generates
  TypeScript from the WIT; rustdoc with `-D warnings`; `cargo deny` (`deny.toml`; only when the lockfile, a manifest,
  `deny.toml` or `ci.yml` changes, and daily in `advisories.yml`); shellcheck.
- `.github/workflows/release.yml`: every push to main whose CI passes makes a dev prerelease,
  `v<next patch>-dev.<run>` (not for prose-only changes; the version is set for the build only,
  never committed; the newest 10 are kept). A stable release is run by hand on main (Actions →
  Release → Run workflow: `bump` or an exact `version`, `dry-run`), only by the maintainer and
  only when CI passed on main's HEAD: it commits `release: zaun-bot <version>` (the workspace
  version, `Cargo.lock`, `@zaun/bot` and its pins, see `scripts/sync-sdk-version.mjs`) with its
  tag, pushes both, and builds the tag. Pushing a tag by hand releases nothing. Both build
  `zbot` for Linux (static musl, x86_64 and aarch64), macOS (x86_64, aarch64) and Windows with
  SHA-256 sums, the example bots as unsigned `.zbot` packages, and the WIT as a tarball, and make
  a GitHub release with a build provenance attestation for every archive and package and notes
  by Workers AI (zaunchat/.github's `release-notes`). It refuses a release while `Cargo.toml` has
  a `[patch]` table, and no release job saves a cache. The SDK goes to crates.io (stable only)
  when the repository variable `PUBLISH_CRATES` is `true` and the `CARGO_REGISTRY_TOKEN` secret
  is set (environment `crates-io`), and to npm (stable only) when `PUBLISH_NPM` is `true`.
  `zbot` is never published to crates.io (`publish = false`, AGPL).
- `.github/dependabot.yml`: weekly Cargo, Actions and npm updates.

## Rules

1. **The WIT is the source of truth.** Every SDK is generated from or written against
   `wit/`. Never add a capability to one SDK that the WIT does not define.
2. **The WIT follows the Zaun specification.** Field names and limits come from §8.13–§8.14
   If the spec and the WIT disagree, the spec wins:
   fix the WIT, and report the discrepancy rather than inventing semantics.
3. **No recursive types** exist in WIT. Nesting (container → children, command → sub-command
   group → sub-command → options) is spelled out level by level. Keep it that way.
4. **WIT keywords** (`flags`, `option`, `string`, `result`, `list`, …) cannot be identifiers;
   escape with `%` (`%flags`) or rename (`value-option`).
5. **Never put remote URLs where the spec requires attachments.** Embed pictures, thumbnails,
   media galleries and files are attachment ids of the same message. Only embed `url`,
   `author.url` and link buttons take `https://` links.
6. **No `unwrap`/`expect` in library code**, no `unsafe`, files ≲ 150 lines, docs on every
   public item. Handlers in examples may ignore `Result`s with `let _ =` but should log failures
   when it helps the reader.
7. **Licence split.** Code under `wit/`, `crates/zaun-bot`, `sdk/` and `examples/` must stay
   MIT OR Apache-2.0 and must never depend on AGPL crates. Only `crates/zbot` (and the host
   runtime, in zaun-community) may link AGPL code.
8. **Do not fake cryptography.** Package signing uses the composite ML-DSA-65 + Ed25519
   construction of spec §3.3 from `zaun-community-protocol`; key files are the registry's
   `SecretKeyFile` (kind `publisher`). Never write a container, a header or a key format by
   hand, and never print key text or the value of `ZBOT_SIGNING_KEY`.
9. Do not commit or push on the user's behalf unless asked; never add AI attribution lines.

## Events and direct messages

- A new event type: add a case to `variant event` in `wit/types.wit`, convert it in
  zaun-community's `crates/zaun-bot-runtime/src/convert/in_event.rs` (and re-vendor the WIT
  there), add a handler with a no-op default to `EventHandler`
  (`crates/zaun-bot/src/handler/trait_def.rs`) and its arm in `handler::dispatch_event`, and to
  the low-level `Bot` (`bot.rs`) and `events::dispatch`; a test in `tests/handler.rs`; the TS
  `client.on` event; the row in `docs/objects.md`'s side-by-side table; and list it in
  `docs/events.md` (with its group).
- Event groups and the capability each needs are defined by the host (zaun-community
  `command::object::bot_events`); keep `docs/events.md` in step with it.
- Members an event names (zaun:bot 1.2): the host calls `event-members.on-event(event,
  members)` instead of the world's `on-event` when a bot exports it (world `bot-sdk`). Both
  SDKs feed the members into their member cache (`crates/zaun-bot/src/member_cache/`,
  `sdk/js/src/client/managers/member-cache.ts`) before dispatching; every other event source
  (member events, interactions, fetches) feeds it too. A new optional export goes into
  `bot-sdk`, never into `bot` (hosts bind `bot`'s exports exactly).
- DMs: `messages.dm` (open + send) and the `dms` interface; `ctx.dm(..)` on both contexts. A
  `dms_closed` refusal is normal, never retry it in a loop.

## Adding a host function end to end

Example: `messages.pin(channel-id, message-id)`.

1. Check the Zaun specification has the matching command (`message.pin`). If not, stop: the
   protocol comes first.
2. Add the function to the interface in `wit/host.wit`, with a doc comment naming the command.
3. `cargo build -p zaun-bot --target wasm32-wasip2`. The bindings regenerate; the function is
   reachable as `zaun_bot::raw::messages::pin`.
4. Add the object method where the object owns the call (`message.pin()`, or a manager's), in
   `crates/zaun-bot/src/`, calling `crate::host::messages::pin`; add its fake to
   `src/testing/fake.rs` (or `fake_admin.rs`) and a test in `tests/fake_host.rs`.
4b. TypeScript: `npm run types -w @zaun/bot` regenerates `sdk/js/src/generated/` (commit it; CI
   fails when it is stale), then add the typed wrapper in `sdk/js/src/api.ts` or `sdk/js/src/raw/` and export it from
   `sdk/js/src/raw.ts` (calls go through `call(..)` so errors become `ZaunError`), a mock in `sdk/js/test/mocks/`, and a test. A new
   interface also needs an import line in `sdk/js/src/wit.ts` (voice, DMs and presence have
   their own modules, `voice.ts`, `dms.ts` and `presence.ts`). Where an object owns the call (a
   message, member, channel, role, the community), add its method in `sdk/js/src/client/`
   through `request('interface.function', ..)`, and the Rust method next to the record's others.
   A new `event` case needs a `ClientEvents` entry (`sdk/js/src/client/events.ts`) and its arm in
   `sdk/js/src/client/dispatch.ts`. A new **world export** changes the TS entry (`export default
   client`, or `export const { init, …, onVoiceEvent, onReview } = client.exports()`): add it to
   `Client.exports()`, `WORLD_EXPORTS` in `crates/zbot/src/build_cmd/js.rs` (the
   shim that lets `export default client` build), the examples, `zbot new`'s template (`crates/zbot/src/scaffold.rs`) and the
   docs, or componentize fails with a missing export.
5. Implement it in the host runtime (`zaun-bot-runtime` in zaun-community): convert the WIT
   arguments to the protocol command and submit it on the bot's connection, so the permission
   engine checks it like any member's command.
6. Document it in `docs/` and, if it needs a grant, in `docs/manifest.md` and `zbot inspect`'s
   plain-words list (`crates/zbot/src/inspect.rs`).
7. Versions (ADR-0021 in zaun-community). The 0.x worlds (0.1.0–0.6.0) are frozen: make no
   new 0.x world. From `zaun:bot@1.0.0` there is one world per major that grows additively:
   a 1.x minor adds functions, interfaces and types, each marked `@since(version = 1.N.0)`,
   and never changes, renames or removes one (wasmtime links a bot to any host of its major
   that has every function it imports, and compares types exactly). The exports and every
   type they reach are frozen at 1.0: a new event kind reaches bots as `event::other` and
   the SDKs decode it; a new export goes in its own exported interface. Anything breaking is
   `2.0.0`. A host that implements a new minor is released before an SDK or zbot release
   builds for it (the world string in `crates/zbot/src/package.rs` must match). `zbot pack`
   writes a 1.x header's minimum world from the `@since` gates, which it reads from `wit/` at
   build time (`crates/zbot/src/gates.rs`): gate every new item (an ungated function counts
   as its interface's gate; a test refuses an ungated interface).

## Limits (spec §8.14, §12)

| Item | Limit |
|---|---|
| Commands per bot | 100 slash, 15 user, 15 message |
| Options / choices per command | 25 / 25; 8 000 scalars of text per command |
| Command name | 1–32, lowercase for slash commands; description 1–100 |
| Initial response | within 3 s (the runtime defers at 2.5 s) |
| Follow-ups / edits | within 15 min; ≤ 10 follow-ups |
| Action rows | ≤ 5 per message, ≤ 5 buttons each, or 1 select |
| Components (V2) | ≤ 40 per message, nested included |
| `custom_id` | 1–100 bytes, unique per message or modal |
| Select options | ≤ 25; label/value/description ≤ 100 |
| Text display | ≤ 4 000 scalars per message or modal in all |
| Modal | title ≤ 45; 1–5 top-level items; text input ≤ 4 000 |
| Embeds | ≤ 10 per message; ≤ 6 000 scalars in all |
| Message content | ≤ 4 000 scalars |
| Package | manifest ≤ 64 KiB; component ≤ 64 MiB |
| Autocomplete | ≤ 25 choices |

## Never

- Never let a bot fetch or embed remote content for display.
- Never add a dependency to the SDK that pulls in AGPL code or a network stack.
- Never widen what a bot can do without a manifest capability the owner sees.
- Never write secrets, keys or message content to logs in examples.
