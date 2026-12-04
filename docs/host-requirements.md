# Host requirements

What a host (zaun-host's `zaun-bot-runtime`, in the zaun-community repository) must implement
for the parts of the `zaun:bot` WIT that this repository defines ahead of it. This repository
owns the contract and the SDKs; the behaviour below is the host's job. One section per feature,
in the order they were added.

## Versions: 0.1.0 and 0.2.0 side by side

`zaun:bot@0.2.0` changes record shapes (`member`, `voice-state`, `voice-event`), adds functions
and adds an export (`on-config-change`). The component model has no optional imports: a
component instantiates only when every function it imports exists with exactly its type.
Therefore:

- **Old bots keep loading only if the host links both worlds.** Keep the 0.1.0 WIT and its
  `bindgen!` output unchanged, add a second `bindgen!` for 0.2.0, and pick the world from the
  package header's `world` field (`zaun:bot/bot@0.1.0` or `@0.2.0`). For 0.x versions the minor
  number is the compatibility line, so wasmtime never matches a 0.1.0 import to a 0.2.0
  definition: both sets live in one `Linker` without clashing. The 0.1.0 imports can forward to
  the same implementation, converting the narrower records.
- **New calls never trap and are never missing.** A host that links 0.2.0 links every function
  in it. Anything it does not implement yet (a feature, or one case such as seeking a live
  stream) returns `host-error { code: "UNSUPPORTED" }`. The SDKs and examples treat
  `UNSUPPORTED` as "fall back to the 0.1.0 behaviour".
- **A host that does not know 0.2.0 must refuse the package, not half-install it.** Today the
  engine checks the `world` string only for syntax (`valid_world`) and the runtime fails later
  at load time, logging a warning, so the bot is installed but never runs. Refuse unknown world
  versions at `bot.install` / `bot.update` with `BAD_REQUEST` (`field: "world"`) and a message
  naming the supported versions.
- Re-vendor the WIT (`crates/zaun-bot-runtime/wit/`, see its `VENDORED` note) as a second
  directory for 0.2.0, keeping the 0.1.0 files.

## 1. `local_network`: servers next to the host

Manifest: `capabilities.local_network: ["127.0.0.1:8787", ...]` (≤ 8 entries). Each entry is
`host:port` exactly: `localhost`, an IPv4 literal, a bracketed IPv6 literal or a DNS name, and a
port 1–65535. No scheme, path or wildcard. `zbot pack` enforces this; the host must too.

- **Parse it.** The protocol's `Capabilities` (zaun-community-protocol
  `command/object/bot.rs`) has no such field and does not deny unknown fields, so today the
  request is silently dropped. Add `local_network: Vec<String>` with `within` / `intersect`
  rules like `network` (exact string match), and show it on the bot card.
- **Operator ceiling only.** Add `[bots] local_network_allow_list = [...]` (default empty). A
  grant is the intersection of the manifest, the installer's choice and this list. The
  community owner can narrow it but never widen it. With an empty list nothing is granted.
- **`http.fetch`.** For a URL whose `host:port` (default port 80 for `http`, 443 for `https`)
  equals a granted entry: allow `http://` and `https://`, and skip the private-address refusal
  for that address only. Resolve a name once and connect to that result (no rebinding), refuse
  redirects as for `network`, and keep the size and time limits. Any other `http://` URL is
  `invalid-url`; any other private address is still `refused-address`; an address not granted
  is `not-granted(host:port)`.
- **`voice` `source.url`.** The same rule for `play` and `enqueue` URLs. A refused URL is a
  `track-error` (the text names no URL), as for `network` today.
- Never route `local_network` requests through the operator's outbound proxy.
