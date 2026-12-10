# Storage, timers and HTTP

These are host services. Each needs a capability in the [manifest](manifest.md) that the owner
granted; without it the call fails with `NOT_GRANTED`.

## Storage (`storage_bytes`)

A private key-value store per bot, kept on the host in its own database (never the community's)
and limited to the granted bytes.

```rust
use zaun_bot::storage;

storage::set("counter", &42u32.to_be_bytes())?;
let bytes = storage::get("counter")?;            // Option<Vec<u8>>
let keys = storage::list_keys("user:", None, 100)?;
storage::delete("counter")?;
```

TypeScript:

```ts
bot.storage.setJSON('counter', 42);
const n = bot.storage.getJSON<number>('counter');   // number | null
const keys = bot.storage.keys('user:', { limit: 100 });
bot.storage.delete('counter');
```

`QUOTA_EXCEEDED` means the grant is used up. Data survives restarts and updates, moves with the
community's export bundle, and is deleted when the bot is removed (unless the owner keeps it).

Message content you store must go when the message does: delete it on `message.deleted` and
`messages.bulk_deleted`, which a bot with `message_content` always gets (a channel's retention
sweep included), and keep nothing older than the channel's `retention` allows.

## Timers (`timers`)

```rust
use zaun_bot::timers;

let id = timers::after(60_000, "reminder:42")?;  // once, in 60 s
let tick = timers::every(3_600_000, "hourly")?;  // repeating, ≥ 1 s
timers::cancel(id);
```

TypeScript:

```ts
const id = bot.timers.after(60_000, 'reminder:42');  // once, in 60 s
const tick = bot.timers.every(3_600_000, 'hourly');  // repeating, ≥ 1 s
bot.timers.cancel(id);
bot.on('timer', ({ id, tag }) => bot.log.info('timer', id, tag));
```

`Bot::on_timer(id, tag)` runs when one fires. Timers do not survive an instance restart; store
what matters and re-arm timers in `commands()` (called at every start).

Both SDKs do this for you, optionally: `kv::Store` / `Store` (namespaced keys, counters, JSON
values) and `Scheduler` (named timers with a payload, kept in storage and re-armed by
`restore()` at start). See [SDK helpers](sdk-helpers.md#storage-and-timers).

## HTTP (`network`)

```rust
use zaun_bot::http::{fetch, Request};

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
const res = bot.http.fetch('https://api.open-meteo.com/v1/forecast?latitude=30&longitude=31', { timeoutMs: 5_000 });
const forecast = res.json<{ current?: unknown }>();   // HttpError (kind 'not-granted', …) when refused
```

- Only `https://` URLs to hosts in both the bot's grant and the operator's ceiling
  (`local_network` addresses below are the one exception).
- The host resolves the name and **refuses loopback, private, link-local and reserved
  addresses**, so a bot cannot reach the host's own network.
- Requests leave from the host: **the remote server learns the host's network address**, never
  a member's. Owners see the host list on the bot card before granting it.
- Responses are limited in size and time (`too-large`, `timeout`).
- Bots have no sockets, so this is the only way out.

### A server next to the host (`local_network`)

A helper the operator runs beside the host (a media resolver, a speech service) is on a
loopback or private address, which `network` always refuses. The `local_network` capability
names exact `host:port` addresses instead, and those may use plain `http://`:

```toml
[capabilities]
local_network = ["127.0.0.1:8787"]
```

```ts
const res = bot.http.fetch(`http://127.0.0.1:8787/resolve?q=${encodeURIComponent(query)}`);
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
