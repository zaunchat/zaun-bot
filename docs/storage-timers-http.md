# Storage, timers and HTTP

These are host services. Each needs a capability in the [manifest](manifest.md) that the owner
granted; without it the call fails with `NOT_GRANTED`.

## Storage (`storage_bytes`)

A private key-value store per bot, kept on the host in its own database (never the community's)
and limited to the granted bytes.

```rust
use zaun_bot::kv::Store;

let users = Store::new("user");                  // keys "user:…"
users.set_str("M1", "hello")?;
let text = users.get_str("M1")?;                 // Option<String>
let n = users.incr("count", 1)?;                 // a decimal counter
let keys = users.keys()?;                        // every key, without the prefix
users.delete("M1")?;
```

`kv::Store` only prefixes keys and encodes values (JSON too, with the `json` feature: `save`,
`load`); see [SDK helpers](sdk-helpers.md#storage-and-timers). The low-level calls are
`zaun_bot::raw::storage`:

```rust
use zaun_bot::raw::storage;

storage::set("counter", &42u32.to_be_bytes())?;
let bytes = storage::get("counter")?;            // Option<Vec<u8>>
let keys = storage::list_keys("user:", None, 100)?;
storage::delete("counter")?;
```

TypeScript:

```ts
client.storage.setJSON('counter', 42);
const n = client.storage.getJSON<number>('counter');   // number | null
const keys = client.storage.keys('user:', { limit: 100 });
client.storage.delete('counter');
```

`QUOTA_EXCEEDED` means the grant is used up. Data survives restarts and updates, moves with the
community's export bundle, and is deleted when the bot is removed (unless the owner keeps it).

### Counters, compare-and-set and expiring keys (zaun:bot 1.1)

Each is one step on the host: no other call of the bot runs between its read and its write.
They count against `storage_bytes` like `set`.

| Rust (`zaun_bot::raw::storage`) | TypeScript (`client.storage`) | Does |
|---|---|---|
| `increment(key, by)` | `increment(key, by = 1)` | adds `by` (signed 64-bit) to the number at `key` and returns the sum; a missing or expired key counts as 0. The value is decimal text, as `get` returns it; `BAD_REQUEST` when it is not such a number or the sum overflows |
| `compare_and_set(key, expected, new)` | `compareAndSet(key, expected, value)` | sets `key` to `new` (`None` / `null` deletes it) only when its value is `expected` now (`None` / `null`: absent or expired); returns whether it did |
| `set_expiring(key, value, ttl_ms)` | `setExpiring(key, value, ttlMs)` | `set`, and the key expires `ttl_ms` (1 ms to 365 days) from now: `get` no longer sees it and the host deletes it within a minute or so; a later plain `set` keeps it for good |

```rust
let uses = storage::increment("uses:/ping", 1)?;
let took = storage::compare_and_set("lock:daily", None, Some(b"1"))?; // claim once
storage::set_expiring("cooldown:M1", b"", 30_000)?;                    // 30 s cooldown
```

```ts
const uses = client.storage.increment('uses:/ping');                    // bigint
client.storage.setExpiring('cooldown:M1', new Uint8Array(), 30_000);
client.storage.updateJSON<number>('score:M1', (n) => (n ?? 0) + 5);   // compare-and-set, retried
```

A bot that uses any of these needs a host that runs zaun:bot 1.1.0
([host requirements](host-requirements.md#13-zaunbot-110)).

Message content you store must go when the message does: delete it on `message.deleted` and
`messages.bulk_deleted`, which a bot with `message_content` always gets (a channel's retention
sweep included), and keep nothing older than the channel's `retention` allows.

## Timers (`timers`)

```rust
use zaun_bot::raw::timers;

let id = timers::after(60_000, "reminder:42")?;  // once, in 60 s
let tick = timers::every(3_600_000, "hourly")?;  // repeating, ≥ 1 s
timers::cancel(id);
```

TypeScript:

```ts
const id = client.timers.after(60_000, 'reminder:42');  // once, in 60 s
const tick = client.timers.every(3_600_000, 'hourly');  // repeating, ≥ 1 s
client.timers.cancel(id);
client.on('timer', ({ id, tag }) => client.log.info('timer', id, tag));
```

`EventHandler::timer(ctx, id, tag)` (TypeScript: the `timer` event) runs when one fires. Timers
do not survive an instance restart; store what matters and re-arm timers in `start`
(TypeScript: `client.on('init')`), called at every start.

Both SDKs do this for you, optionally: `kv::Store` / `Store` (namespaced keys, counters, JSON
values) and `Scheduler` (named timers with a payload, kept in storage and re-armed by
`restore()` at start). See [SDK helpers](sdk-helpers.md#storage-and-timers).

## HTTP (`network`)

```rust
use zaun_bot::raw::http::{fetch, Request};

let res = fetch(&Request {
    method: "GET".into(),
    url: "https://api.open-meteo.com/v1/forecast?latitude=30&longitude=31".into(),
    headers: vec![],
    body: None,
    timeout_ms: Some(5_000),
})?;
```

TypeScript:

```ts
const res = client.http.fetch('https://api.open-meteo.com/v1/forecast?latitude=30&longitude=31', { timeoutMs: 5_000 });
const forecast = res.json<{ current?: unknown }>();   // HttpError (kind 'not-granted', …) when refused
```

- Only `https://` URLs to hosts in both the bot's grant and the operator's ceiling
  (`local_network` addresses below are the one exception).
- The host resolves the name and **refuses loopback, private, link-local and reserved
  addresses**, so a bot cannot reach the host's own network.
- Requests leave from the host: **the remote server learns the host's network address**, never
  a member's. Owners see the host list on the bot card before granting it.
- Responses are limited in size and time (`too-large`, `timeout`).
- Bots have no sockets, so this (and its streamed form below) is the only way out.
- Rust has no object layer over HTTP: `zaun_bot::raw::http` is the API.

### Streamed responses (zaun:bot 1.1)

`fetch` waits for the whole body. For server-sent events, long polls and large bodies, open a
stream and read it in pieces between other work:

| Rust (`zaun_bot::raw::http`) | TypeScript (`client.http`) | Does |
|---|---|---|
| `fetch_stream(&req)` | `stream(url, init?)` | the request, as `fetch` makes it (the same grants, address rules and redirects); returns the status, headers and a stream id without waiting for the body |
| `read_stream(id, max_bytes, wait_ms)` | `stream.read({ maxBytes?, waitMs? })` | up to `max_bytes` (1 B to 1 MiB; TS default 64 KiB), waiting at most `wait_ms` (up to 10 000; TS default 10 000). Empty: nothing arrived in that time. `None` / `null`: the body ended and the stream is closed |
| `close_stream(id)` | `stream.close()` | closes it before its end; closing a closed stream does nothing |

The TypeScript stream is also async-iterable (`for await (const chunk of s)`), with `text()` and
`lines()` (server-sent events, NDJSON). The bare calls by stream id, `fetchStream`,
`readStream` and `closeStream`, are on `client.http` too.

- At most **4 streams** open at once (`transport("too many streams")` past that), each at
  most **256 MiB**; the host closes a stream not read for **60 s**. `read_stream` on a closed
  or unknown stream is `transport("unknown stream")`.
- A read that waits holds the bot's only thread: wait briefly in handlers, or read from a
  timer (`every(1_000, "sse")`) with a short `wait_ms`.

```ts
// Open once, then read what arrived on each tick of a 1 s timer.
let sse = client.http.stream('https://example.com/events', { headers: { accept: 'text/event-stream' } });
client.timers.every(1_000, 'sse');
client.on('timer', ({ tag }) => {
  if (tag !== 'sse') return;
  const chunk = sse.read({ waitMs: 100 });
  if (chunk === null) sse = client.http.stream('https://example.com/events'); // ended: reopen
  else if (chunk.length > 0) handle(new TextDecoder().decode(chunk));
});
```

There are no outbound WebSockets ([why](zaun-bot-1.1.md#not-in-11)).

### A server next to the host (`local_network`)

A helper the operator runs beside the host (a media resolver, a speech service) is on a
loopback or private address, which `network` always refuses. The `local_network` capability
names exact `host:port` addresses instead, and those may use plain `http://`:

```toml
[capabilities]
local_network = ["127.0.0.1:8787"]
```

```ts
const res = client.http.fetch(`http://127.0.0.1:8787/resolve?q=${encodeURIComponent(query)}`);
```

```rust
let res = fetch(&Request {
    method: "GET".into(),
    url: "http://127.0.0.1:8787/resolve?q=lofi".into(),
    headers: vec![],
    body: None,
    timeout_ms: Some(10_000),
})?;
```

**Operator-only.** The address must also be in the operator's ceiling; the owner cannot grant
it otherwise, and most hosts allow none. A request outside the grant fails with
`not-granted` (TS `HttpError` kind `'not-granted'`). Make the address configurable
([configuration](manifest.md)) rather than hard-coding it, and handle the refusal.
