# Limits

From the Zaun specification §8.13–§8.14 and §12. Hosts may set stricter values.

| Item | Limit |
|---|---|
| Bots per community | ≤ 50 (operator default 20) |
| Package | header ≤ 4 KiB, manifest ≤ 64 KiB, component ≤ 64 MiB |
| Manifest | name 1–32; description ≤ 400; ≤ 32 network hosts; ≤ 8 `local_network` addresses; storage ≤ 1 GiB |
| Commands per bot | 100 slash, 15 user, 15 message |
| Command | name 1–32, description 1–100, ≤ 25 options, ≤ 25 choices, ≤ 8 000 scalars of text |
| Interaction answer | ≤ 3 s (deferred automatically 2.5 s after it reaches the runtime) |
| Follow-ups and edits | ≤ 15 min after the interaction; ≤ 10 follow-ups |
| Autocomplete | ≤ 25 choices |
| Message content | ≤ 4 000 scalars |
| Embeds | ≤ 10 per message, ≤ 6 000 scalars of embed text in all |
| Action rows | ≤ 5 per message; ≤ 5 buttons per row, or 1 select |
| V2 components | ≤ 40 per message, nested included |
| `custom_id` | 1–100 bytes |
| Select | ≤ 25 options; label/value/description ≤ 100; placeholder ≤ 150 |
| Text display | ≤ 4 000 scalars per message or modal in all |
| Modal | title ≤ 45; 1–5 top-level items; text input ≤ 4 000 |
| Interactions (rate) | 60 per member per minute, 1 200 per community per minute (defaults) |
| Memory / CPU per call | 64 MiB / 500 ms (operator defaults) |
| Timers | repeating interval ≥ 1 s |

## Voice

| Limit | Value |
|---|---|
| Queue | 100 tracks |
| `play_url` download | 128 MiB per track |
| `play_ogg` bytes | 16 MiB per call |
| Pushed Opus packet | 2.5–120 ms, at most 1 000 bytes |
| Pushed buffer | 3 s (then `BUSY`) |
| Voice stays | one per bot |
| Volume | 0–200 % (100 on join); needs an Opus encoder in the host |
| Audio stream | one per bot; buffer 3 s (then `BUSY`); low-water 20–2 000 ms (default 200); PCM 8/12/16/24/48 kHz, 1–2 channels, needs an Opus encoder |
| Queue indexes | 0-based in the API; `remove`/`move` past the end: `NOT_FOUND` |
