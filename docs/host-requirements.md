# Host requirements

What a host (zaun-host's `zaun-bot-runtime`, in the zaun-community repository) must implement
for the parts of the `zaun:bot` WIT that this repository defines ahead of it. This repository
owns the contract and the SDKs; the behaviour below is the host's job. One section per feature,
in the order they were added.

## Versions from 1.0: one world that grows

ADR-0021 in zaun-community. After 0.6.0 no 0.x world is made. `zaun:bot@1.0.0` is one world
per major version that grows additively:

- **A minor only adds**: functions, interfaces and types, each marked
  `@since(version = 1.N.0)`. Nothing existing changes, is renamed or is removed; anything
  that must is `2.0.0`.
- **Hosts link one implementation.** A host implements the newest 1.x it knows and defines
  its interfaces under that version only. wasmtime matches a `1.m` import to the host's `1.N`
  definition in either direction, and type-checks only the functions the component imports.
  So a bot runs on any host of its major that has every function it uses, older or newer
  than its build; on a host that lacks one, loading fails naming the function.
- **The exports are frozen at 1.0**, with every type they reach (`event`, `interaction`,
  `member`, `message`, …): the host calls them through its own bindings, which compare types
  exactly. New event kinds reach bots as `event::other(type, json)`, which the SDKs decode. A
  new export goes in its own exported interface, which a host looks up and skips when absent.
- **A package's header names its minimum.** For 1.x, `zbot` writes the oldest 1.x world that
  has every item the component imports (the largest `@since` among them). Registries check
  that it is not above the component's import version; hosts install it when they run that
  minor or newer, and report their worlds in `bot.list` (`worlds`).
- Within the world a host knows, every function is linked; one it cannot serve answers
  `UNSUPPORTED`.

`zaun:bot@1.0.0` is 0.6.0 with every type unchanged, plus the `channels` interface (section
12). A host links the 0.6.0 imports to the same implementation, as it did for each 0.x world.

| World | Needs | Adds |
|---|---|---|
| `zaun:bot@1.0.0` | zaun-host 0.9.0 | `channels` (section 12) |
| `zaun:bot@1.1.0` | zaun-host 0.10.0 | roles, voice moderation, AutoMod, invitations, attachments, search, … (section 13) |
| `zaun:bot@1.2.0` | nothing (the export is optional; a host after 0.11.0 calls it) | the `event-members` export: each event's members, handed over (section 14) |
| `zaun:bot@1.3.0` | a zaun-host with encrypted channels (ADR-0023) | `channels.encrypted`, `channels.create-encrypted`; metadata-only delivery in encrypted channels (section 15) |

The rest of this section is the 0.x history, which hosts keep running unchanged.

## Versions: 0.1.0 and 0.2.0 side by side

`zaun:bot@0.2.0` changes record shapes (`member`, `voice-state`, `voice-event`), adds functions
and adds an export (`on-config-change`). The component model has no optional imports: a
component instantiates only when every function it imports exists with exactly its type.
Therefore:

- **Old bots keep loading only if the host links both worlds.** Keep the 0.1.0 WIT and its
  `bindgen!` output unchanged, add a second `bindgen!` for 0.2.0, and pick the world from the
  package header's `world` field (`zaun:bot/bot@0.1.0` or `@0.2.0`). For 0.x versions the minor
  number is the compatibility line (wasmtime 51: `alternate_lookup_key` in wasmtime-environ's
  `component/names.rs` keys `0.1.x` and `0.2.x` apart), so wasmtime never matches a 0.1.0
  import to a 0.2.0 definition: both sets live in one `Linker` without clashing. The 0.1.0 imports can forward to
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

`zaun:bot@0.3.0` is 0.2.0 plus `retention: option<retention>` on `channel` (section 10). The
same rules apply: a host links 0.1.0, 0.2.0 and 0.3.0 side by side (a third directory,
`wit/0.3.0/`), and hands 0.1.0 and 0.2.0 bots channels without `retention`.

`zaun:bot@0.4.0` is 0.3.0 plus `review-kind`, `review-item`, `verdict` and the `on-review`
export (section 11). No 0.3.0 type changed, so the 0.3.0 imports forward to the 0.4.0
implementation unchanged, and a 0.3.0 bot simply has no `on-review`.

`zaun:bot@0.5.0` adds `messages.bulk-delete`, `community.ban` / `unban` /
`set-display-name`, `status-text` and `status-emoji` on `member`, the `audit` interface
(`audit.list`) and the events `member-banned`, `member-unbanned`, `voice-state-updated`,
`invite-created` and `invite-used`, and changes `message-updated` to carry `message-update`
(the message, `is-dm` and the text `before` the edit). The `member` record and the `event`
variant changed, so a host converts both for older bots to their own world's shapes: members
without the status fields, `message-updated` without `before`, and the new events as `other` (their wire type and JSON).

`zaun:bot@0.6.0` adds `messages.pin`, `unpin` and `pins` (the protocol's `message.pin`,
`message.unpin` and `channel.pins`, specification §8.5) and the record `pinned-message`. No
0.5.0 type changed, so a host links the 0.5.0 imports under their `@0.5.0` names to the same
implementation, and calls a 0.5.0 bot's exports with the 0.6.0 types unchanged. `pin` and
`unpin` are ordinary commands on the bot's connection (`VIEW_CHANNEL` + `PIN_MESSAGES`, ≤ 250
pins per channel); `pins` is `channel.pins` with `limit` 1–50, its `messages` as
`message.history` returns them (stripped without `message_content`). `channel.pins_updated`
still reaches every bot as `other`. A host without 0.6.0 refuses the package at install.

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

## 2. Bot configuration

Manifest: `config: { "<key>": { "description": "...", "default": "...", "secret": true } }`.
Keys are `[a-z][a-z0-9_]{0,63}`, at most 32; descriptions 1–200 characters; defaults ≤ 4 KiB;
a `secret` key has no default. Today the host passes an empty list to `init`
(`Vec::new()` in `zaun-host/src/bots/bridge/engine_out.rs`).

- **Parse it.** The protocol's `Manifest` drops unknown fields today; add `config` with the
  rules above, so `bot.install` refuses a malformed table.
- **Store values per installation**, beside the grants. Secret values are encrypted at rest
  like other host secrets, included in exports only under the export's encryption, never
  written to logs or the audit log (log the key only), and never returned by `bot.info`.
- **Who sets them: only whoever controls the host**, as for installs and grants:
  - the operator: `zaun-host bot config <bot> [--set key=value]... [--unset key]... [--list]`
    (`--list` prints secrets as `••••`);
  - the community owner over the protocol: an owner-only `bot.configure { bot_id, set: { key:
    value }, unset: [key] }`. Clients show the manifest's descriptions and defaults, and mask
    secret fields.
  - Refuse keys the manifest does not declare (`BAD_REQUEST`, `field: "config.<key>"`) and
    values over 4 KiB.
- **What the bot receives**, at `init` and in `on-config-change`: every declared key with the
  owner's value or else its default, and keys with neither left out. Never pass undeclared keys.
- **Changes.** After a change commits, call `on-config-change` with the full list on the bot's
  thread (one call at a time, like any export). Do not restart the instance. A 0.1.0 bot has no
  such export: restart it instead, so `init` sees the new values.
- **Updates.** A new version's manifest may add or drop keys: keep values for keys that remain,
  drop the rest, and apply new defaults. Changing configuration is not a grant change and needs
  no approval.
- Members' bot cards show which keys exist (not their values), so a member can see that a bot
  is configured with, for example, an API key.

## 3. Members' voice state

WIT: `member.voice-channel: option<id>` (types) and `voice-state.participants: list<id>`
(voice).

- **`voice-channel`** is the voice channel the member is connected to, from the host's voice
  participant table, or `none`.
  - In an interaction's `member` (the invoker) the host must always fill it. It is what lets
    `/play` join the caller.
  - Everywhere else a `member` appears (events, `resolved`, `get-member`, `list-members`), fill
    it the same way.
  - Leave it `none` when the bot lacks `VIEW_CHANNEL` on that channel, so a bot learns nothing
    about channels hidden from it.
  - Moving between channels is a `member-updated` event only when the bot subscribed to
    `members`. Bots are not told about every voice move.
- **`participants`** lists the members in the bot's current voice channel, without the bot,
  in join order; empty when the bot is in no channel.
  - It must be exact: bots leave when it is empty (the "leave when alone" pattern).
  - Keep it consistent with `member-joined` / `member-left` voice events: the list a bot reads
    while handling `member-left(x)` no longer contains `x`.
- 0.1.0 bots see neither field; convert by dropping them.

## 4. Queue control

WIT (voice): `remove(index) -> result<option<string>>`, `move(from, to)`, `shuffle()`,
`clear-queue()`, `set-loop(loop-mode)`, `enum loop-mode { off, track, queue }`,
`voice-state.loop-mode`, and the voice event `queue-ended`. Every call returns
`result<_, host-error>`, so a host without the feature answers `UNSUPPORTED`.

- Indexes are 0-based into the queue as `voice-state.queued` shows it. The playing track is not
  in the queue.
  - `remove` and `move` answer `NOT_FOUND` for an index past the end.
  - `move(from, to)` removes the track at `from` and inserts it at `to`, clamping `to` to the
    end.
- `shuffle` reorders the queue uniformly at random. `clear-queue` empties it, and neither
  touches the playing track. `stop` keeps its meaning (end the track and clear the queue).
- **Loop**, applied when a track ends by playing out:
  - `track`: play it again;
  - `queue`: append it to the queue, then go on;
  - `off`: go on.
  - `skip` always goes on, whatever the loop, and with `queue` the skipped track is requeued.
  - A track that fails (`track-error`) is never looped.
  - The mode resets to `off` when the bot joins or leaves a channel.
- **`queue-ended`** is sent once, when a track ends with an empty queue (after loop rules) and
  the player turns idle. It is not sent after `stop`, `leave` or the stay ending (`ended`).
- The queue limit stays 100. Looping a full queue in `queue` mode never fails: the ended
  track takes its own freed place.
- 0.1.0 bots: `voice-state` without `loop-mode`, and no `queue-ended` event (drop it).

## 5. Position and length

WIT (voice): `voice-state.position-ms: u64`, `voice-state.duration-ms: option<u64>` and
`seek(ms) -> result<_, host-error>`.

- **`position-ms`** is the media time of the current track that has been sent to listeners, not
  time since the track started.
  - Pauses and auto-pauses do not advance it.
  - It is 0 when idle.
  - Hosts that skip-ahead-and-buffer report what was played, not what was fetched.
- **`duration-ms`**:
  - From the container, where it says: the last Ogg granule position, or WebM `Duration`
    and cues. A `duration_ms` returned by the media server is not part of this contract.
  - `none` for live streams (no length, or unknown `Content-Length` and no duration
    metadata), for pushed audio, and until the host knows.
  - Once known for a track it stays the same.
- **`seek(ms)`**:
  - Moves playback to the first packet at or after `ms`. For an `https`/`http` source this
    needs HTTP range requests: re-request with `Range`, then search on Ogg pages (bisection
    on granule positions) or WebM cues.
  - Past the end, the track ends as if it played out (loop rules apply).
  - Answers `CONFLICT` when nothing plays.
  - Answers `UNSUPPORTED` for live streams (no length or no range support), for `pushed`
    tracks, and while the host has no seeking at all.
  - Listeners hear no gap longer than the fetch.
- 0.1.0 bots: drop both fields.

## 6. WebM Opus sources

`voice` `source.url` may point at WebM Opus: Opus in WebM/Matroska, `Content-Type:
audio/webm`, as YouTube serves itag 251 and `yt-dlp -f 251` downloads it. The WIT does not
change, only what a URL may hold.

- **Demux only.** The packets are already Opus at 48 kHz, so send them unchanged: no decode, no
  re-encode.
  - Detect the format from the bytes (EBML magic `1A 45 DF A3`, Ogg `OggS`), not from the URL
    or `Content-Type`.
  - Read the `A_OPUS` track's `SimpleBlock`s and `BlockGroup`s, and handle lacing.
  - Take timing from cluster timecodes and block offsets, ignore video tracks, and skip
    `CodecDelay`/pre-skip as for Ogg.
- **Streaming.** Play as it arrives, as for Ogg. Unknown-size segments and clusters (live WebM)
  must work.
- **Length and seeking (section 5).** `duration-ms` comes from `Info/Duration`. Seeking uses
  `Cues` when present, or else answers `UNSUPPORTED`.
- **Limits.** The same as Ogg URLs: 128 MiB per track, the same grants (`network` or
  `local_network`), no redirects.
- **A host without WebM** fails such a track with `track-error("unsupported audio format")`
  (no URL in the text) and goes on to the next one. `play` itself cannot know the format before
  fetching, so it still returns `ok`.

## 7. Volume

WIT (voice): `set-volume(percent: u16) -> result<_, host-error>`, 0–200, 100 when the bot
joins.

- **Until the host has an Opus encoder, answer `UNSUPPORTED`** and never trap. Bots call it
  now and tell the member.
- Above 200: `BAD_REQUEST` with detail `percent`. The SDKs check this first, but other
  languages may not.
- With an encoder:
  - decode each packet to PCM and scale by `percent / 100`;
  - soft-clip or limit above 100 % so loud tracks do not distort;
  - re-encode at the source's frame size and a bitrate near the source's.
  - At exactly 100 %, pass packets through untouched (no decode).
  - Apply changes within about 100 ms, ramping over one or two frames to avoid clicks.
  - It applies to every source, pushed audio included, and stays across tracks until the bot
    leaves.
- Report the setting in no new field (0.2.0 has none). A later WIT may add `voice-state.volume`.

## 8. Low-level audio output

WIT: a new interface `audio` (`open`, `write-opus`, `write-pcm`, `buffered-ms`, `clear`,
`close`) imported by the 0.2.0 world, and the voice events `audio-low(u32)` and
`audio-closed`. Capability `voice`, with the same `CONNECT`/`SPEAK` rules as the player.

- **One stream per bot, output only.** The host never delivers members' audio to a bot. A
  receive path would need its own capability, grant review and member-visible notice; it is
  not part of 0.2.0.
- **`open(options)`**:
  - `CONFLICT` when the bot is in no voice channel, or a stream is already open.
  - `BAD_REQUEST` for a sample rate outside 8000/12000/16000/24000/48000, channels outside
    1–2, or `low-water-ms` outside 20–2000 (default 200).
  - `UNSUPPORTED` for `pcm` until the host has an Opus encoder.
  - Opening pauses the player: the current track keeps its position and the queue waits.
    `voice-state.current` shows the stream's `title` while it plays.
- **Writes**:
  - `write-opus` takes packets as the pushed-track `push` does (2.5–120 ms, ≤ 1000 bytes).
  - `write-pcm` takes interleaved `s16` samples at the stream's rate. The host cuts them into
    20 ms frames, keeps any remainder for the next write, and pads the final frame with
    silence on a draining `close`.
  - Both return the buffered ms and answer `BUSY` with `retry-after-ms` above 3 s buffered,
    accepting nothing of that call.
  - Calling the write that does not match the stream's format is `CONFLICT`.
- **Pacing.** When the buffer drops below the low-water mark, send `audio-low(buffered-ms)`
  once. Send it again only after the next write, so a bot that cannot keep up is not flooded.
  When the buffer runs dry, send silence frames (or stop sending, as for pauses) and keep the
  stream open.
- **`clear`** drops the buffer within one frame. **`close(true)`** plays out the buffer, then
  closes; **`close(false)`** closes at once.
  - Every close, and the voice stay ending, sends `audio-closed` once and resumes the player
    where it paused.
  - `leave` closes the stream too.
- **Encoding (PCM).** Opus at the stream's rate and channel count, 20 ms frames, voice or audio
  application by rate. It shares the encoder with volume (section 7), which also applies to the
  stream.
- 0.1.0 bots do not import `audio`, and get neither event (drop them).

## 9. Mentions

The WIT is unchanged (`mentions` on `message-body` and `message`, both 0.1.0 and 0.2.0); the
SDKs build and read it. What a host must do so bots get what [mentions](mentions.md) says:

- **Honour** `mentions` on every message a bot sends (`message.send`, interaction replies and
  follow-ups): `@everyone` and roles that are not mentionable only with `MENTION_EVERYONE`;
  drop members not in the community and unknown roles, without an error.
- **Keep them.** Store the honoured member and role mentions with the message, so
  `messages.history` returns them as `message.created` carried them.
- **Edits.** `messages.edit` and the interaction edits pass `mentions`: when present they
  replace the message's mentions, honoured the same way (naming anyone needs
  `SEND_MESSAGES`), and `message.updated` carries them; when absent the mentions stay and
  `message.updated` omits them (the bot then gets an empty `mentions`).
- **Message content.** A bot without `message_content` gets a message whole when its stored
  `mentions.members` names the bot: live, in `messages.history`, and in its edits.

zaun-host does all of this from zaun-community commits 3706538, cd88bc6 and 6fc1166 (not in a
release yet). An older host honours and delivers mentions on new messages only: history
returns `everyone` alone, edits ignore `mentions`, and a mentioned bot without
`message_content` reads the message only live.

## 10. Channel retention and deletions (0.3.0)

WIT: `channel.retention: option<retention>`, with `max-age-s` and `max-count` (both
`option<u64>`), from the channel object's `retention` (specification §8.2). What a host must
do so bots can honour it (specification §8.13, "Message-content capability"):

- **Fill it** wherever a channel reaches a 0.3.0 bot: `community.get-channel`,
  `list-channels`, `dms.*`, and the `channel-created`, `channel-updated` and `dm-created`
  events. `none` when the channel has no limit; a limit that is absent stays `none`.
- **Always deliver deletions to `message_content` bots.** A bot holding `message_content`
  gets `message-deleted` and `messages-bulk-deleted` whatever its manifest's `events` say,
  including the host's own `messages.bulk_deleted` when a channel's retention removes
  messages (`actor_id: null`). Such a bot must drop what it kept, and this is how it learns.
- **0.1.0 and 0.2.0 bots** get the same deletions; only the record field is new.
- **Auto-defer** (specification §8.14): the 2.5 s clock starts when the interaction reaches the
  runtime, not when its handler starts, so an interaction queued behind a slow call is deferred
  while it waits. Its handler's later message or update is routed to the deferred response;
  a later `defer` is a no-op, and a later `modal` is `CONFLICT` (detail `deferred`).

zaun-host does all of this from zaun-community `fix/spec-review` (merge 20d30b8, not in a
release yet).

## 11. Pre-delivery review (0.4.0)

WIT: `export on-review: func(item: review-item) -> verdict`, capability `review` (specification
§8.13 "Review"; user guide: `review.md`). What the host does:

- **Grant.** `review` is a capability like the others: in the manifest, shown to the owner at
  install, in the bot card's capabilities. Only a hosted bot built for 0.4.0 or later may ask
  for it (`BAD_REQUEST{field: "manifest.capabilities.review"}` otherwise); an external bot
  cannot be granted it.
- **Hold.** A member's `message.send` or `message.edit` in a channel a running review bot can
  view is held after every other check passed. Nothing is stored or sequenced, and the command
  is not answered, until each review bot (install order) answered. Bots' own messages and DMs
  are not reviewed; nobody else is skipped.
- **Verdicts.** All allow: the command runs again with every check and is answered as usual.
  The first block: `BLOCKED{reason}` (≤ 200 characters) on the original `request_id`, audited
  as `message.block`. Flags: published, then a report per flag with the bot as reporter.
- **Failure.** A bot that does not answer within `[bots] review_timeout_ms` (default 3 000), a
  trap, a full queue or a stopped bot: the community's `review_failure` (`open` publishes,
  `closed` refuses with `BLOCKED{reason: "review unavailable"}`). The call gets the time left to
  that deadline and is interrupted past it.
- **Idempotency.** A resend while held runs nothing and asks no bot again; after the decision it
  gets the same answer.

zaun-host does all of this from zaun-community `feat/review-hook` (not in a release yet).

## 12. Channels and their overrides (1.0.0)

WIT: `interface channels` (`create`, `edit`, `delete`, `overrides`, `set-overrides`) and the
types `override-target`, `permission-override`, `new-channel` and `channel-edit`. Each call is
the protocol command on the bot's connection, so the engine decides as for any member:

- `create` is `channel.create` (`MANAGE_CHANNELS`, also in the parent category); its
  `overrides` are checked like `channel.permissions.update`. Answer: the channel.
- `edit` is `channel.update` with the fields that are `some`; `topic` and `parent-id` take
  `some(none)` as JSON `null`. Answer: the channel.
- `delete` is `channel.delete`.
- `overrides` reads the channel's stored `overrides` from `sync.snapshot` (the channels the bot
  can see); `NOT_FOUND` for one it cannot see.
- `set-overrides` is `channel.permissions.update` (`VIEW_CHANNEL` + `MANAGE_ROLES` in the
  channel; only bits the bot holds there; roles below its top role, members below it or
  itself).
- Permission bits are numbers in the WIT and canonical decimal strings on the wire; override
  targets are `{"t": "role" | "member", "c": id}`.

## 13. zaun:bot 1.1.0

ADR-0022 in zaun-community; the overview is [zaun:bot 1.1](zaun-bot-1.1.md). **1.1.0 needs
zaun-host 0.10.0 (unreleased).** Every new item is gated `@since(version = 1.1.0)`; nothing
of 1.0.0 changes.

**The minimum world.** `zbot pack` and `zbot release` write into a 1.x header the oldest 1.x
world that has every `zaun:bot` interface and function the component imports (the largest
`@since` among them, at least 1.0.0, never above the build). A Rust bot built with this SDK
that calls nothing new keeps a `zaun:bot/bot@1.0.0` header and installs on zaun-host 0.9.0;
one that calls `roles::create` gets `@1.1.0`. A TypeScript bot always imports the whole world
(jco componentize imports every interface and function of it), so its header is the SDK's
world: 1.1.0. Registries accept a header `1.m.0` when every `zaun:bot` import is `@1.n.p`
with `n ≥ m` (zaun-registry, by structure); a host installs it when it runs `1.m` or newer.

What the host does, per interface (each call is the protocol command on the bot's
connection, so the engine checks permissions, hierarchy, lockdowns and rate limits, and
audits it, as for a member):

- `roles.*` → `role.create` / `update` / `delete` / `reorder`; never `MANAGE_BOTS` in a
  role's permissions, only bits the bot holds.
- `voice-moderation.*` → `voice.moderate` (`mute`, `deafen`, `move` with a channel,
  `disconnect`).
- `automod.*` → `automod.rules.list` / `create` / `update` / `delete`. The `automod` event
  group (`automod.alert`, `automod.rules_updated`) reaches bots as `event::other`; an alert
  only on a channel the bot can view, with `matched` emptied for a bot without
  `message_content`.
- `audit.query` → `audit.list` with `target_id`.
- `invites.*` → `invite.create` / `list` / `revoke` / `uses`.
- `attachments.*` → `attachment.download`, served from the host's stored copy and checked
  against its SHA3-256; limited, without `message_content`, to messages that concern the bot.
  A relay-only file is `UNSUPPORTED` (`relay_only`). `download` refuses past 16 MiB
  (`PAYLOAD_TOO_LARGE`); `read` takes 1 B to 4 MiB.
- `messages.get` → `message.get` (new), content stripped as in `history`.
- `reactions.*` → `reaction.list` (new), `reaction.remove` with `member_id`, `reaction.clear`
  (new).
- `search.messages` → `message.search`; `NOT_GRANTED` without `message_content`.
- `community-settings.*` → `community.get` (with `member_count`), `community.update` (system
  channel and default slowmode; `review_failure` stays the owner's).
- `community.search-members` / `members-with-role` → `member.list` with `query` / `role_id`
  (capability `members`).
- `access.*` → `member.permissions` (new); `permissions-of` needs capability `members`,
  `my-permissions` nothing.
- `presences.*` → `presence.list` (capability `presence`).
- `expressions.*` → the snapshot's `expressions`, `expression.upload` then `create`,
  `update`, `delete`.
- `storage.increment` / `compare-and-set` / `set-expiring` run in the runtime (the bot's own
  database), each as one step; expired keys read as absent and are swept within about a
  minute; TTL 1 ms to 365 days.
- `http.fetch-stream` / `read-stream` / `close-stream` run in the runtime with `fetch`'s
  grants, address rules and redirects: at most 4 open streams, 1 MiB a read, a 10 s wait,
  256 MiB a stream, closed after 60 s unread.

## 14. zaun:bot 1.2.0

1.2.0 adds no import: only an exported interface, `event-members`, in a new world `bot-sdk`
(`bot` plus that export). Hosts keep binding `bot`; the SDKs build `bot-sdk`. A bot's header
is unchanged (its minimum comes from its imports), so it installs on every host it did before.

A host that knows 1.2.0 (zaun-host after 0.11.0):

- looks up `zaun:bot/event-members@1.2.0` in each 1.x instance (wasmtime finds a `@1.n` export
  by its line); when present it calls `event-members.on-event(event, members)` instead of the
  world's `on-event`, for every event;
- fills `members` from the engine's copy of the envelope for bots: `body.members`, the author of
  a `message.created` / `message.updated`, the member of a `reaction.added` /
  `reaction.removed`, as `{member_id, bot_id?, display_name, role_ids}`. Members that left, are
  banned or wait for admission are left out. It is what every member sees beside a message, so
  it needs no capability; people's copies never carry it.

An older host never looks for the export and calls `on-event`; the SDKs then fill their member
cache from events and fetches as before ([members](members.md)).

## 15. zaun:bot 1.3.0: encrypted channels

ADR-0023 and specification §8.18 in zaun-community. 1.3.0 adds two functions to `channels`,
both gated `@since(version = 1.3.0)`; no type or function of 1.2.0 changes (`channel` cannot
gain an `encrypted` field within 1.x, hence a function). A bot that imports neither keeps its
older minimum world. A TypeScript bot imports the whole world, so one built with `@zaun/bot`
0.10.0 needs a host that runs 1.3.0.

A host that implements 1.3.0:

- **links the new functions.** `channels.encrypted(channel-id)` answers the channel's
  `encrypted` flag from the bot's `sync.snapshot` (absent is `false`), `NOT_FOUND` for a channel
  the bot cannot see. `channels.create-encrypted(channel)` is `channel.create` with
  `encrypted: true`, otherwise exactly as `create` (`BAD_REQUEST`, field `encrypted`, for a kind
  other than `text` or `announcement`). A hosted bot is never added to the channel's MLS group
  (the engine refuses such a commit); creating the channel does not make it a member of one.
- **delivers metadata only in encrypted channels.** `message-created` and `message-updated` carry
  `content: ""`, no `embeds` and no `components`, and `message-update.before` is `none`, whatever
  the bot's `message_content` grant. The rest of the message stays as for any member: author,
  timestamps, flags, `reply-to`, `mentions`, attachment records, interaction metadata. The
  `sealed` ciphertext is never handed to a hosted bot (no WIT type carries it).
  `messages.history`, `messages.get`, `messages.pins` and `search.messages` return messages of
  an encrypted channel the same way (search finds none: sealed messages are not indexed).
  `on-review` is never called for a post or edit there.
- **refuses posts there.** `messages.send` and `messages.edit` in an encrypted channel answer
  `host-error { code: "BAD_REQUEST", detail: some("sealed") }`, the engine's
  `BAD_REQUEST{field: "sealed"}`, mapped as every `BAD_REQUEST` is. So does an interaction
  response or follow-up that would create or edit a message in the channel; ephemeral responses
  (and the runtime's own ephemeral defer at 2.5 s) are not posted in the channel and work as
  elsewhere. The SDKs recognise this refusal (`is_encrypted_channel`, `isEncryptedChannel`).
- System messages the host writes for the bot's own actions (the "pinned a message" notice)
  carry no text and are allowed, as for members.

Attachment bytes in an encrypted channel are the uploader's ciphertext; `attachments.download`
and `read` hand over bytes the bot cannot decrypt. A host may refuse them there instead; the
SDKs do not depend on either answer.
