# Voice and music

A bot with the `voice` capability can join a voice channel and play audio: a music bot, a
soundboard, text-to-speech, an alarm. The **host** joins as the bot and sends the audio in
real time. The bot only says what to play, so a guest never runs a codec, a network stack or a
clock.

```rust
use zaun_bot::Voice;

Voice::join(channel_id)?;                                         // returns once audio can flow
Voice::play_url("https://music.example.org/intro.opus", Some("Intro"))?;
Voice::enqueue_url("https://music.example.org/song.opus", Some("Song"))?;
Voice::pause();
Voice::resume();
Voice::skip();
Voice::stop();                                                    // and clear the queue
Voice::leave();
```

TypeScript:

```ts
client.voice.join(channelId);                                    // returns once audio can flow
client.voice.play({ url: 'https://music.example.org/intro.opus', title: 'Intro' });
client.voice.enqueue({ url: 'https://music.example.org/song.opus', title: 'Song' });
client.voice.pause();
client.voice.resume();
client.voice.skip();
client.voice.stop();                                             // and clear the queue
client.voice.leave();
```

In TypeScript, `export default client` exports `onVoiceEvent` with the rest of the world's
entry points.

The complete bot is [`examples/rust/music`](../examples/rust/music) (and
[`examples/ts/music`](../examples/ts/music)): `/play` by name or URL, joining the caller, `/join`,
`/queue`, `/skip`, `/pause`, `/resume`, `/stop`, `/leave`, `/remove`, `/move`, `/shuffle`,
`/clear`, `/loop`, `/nowplaying` (with a progress bar), `/seek`, `/volume`, `/tone` (low-level
audio), and buttons on the
now-playing message.

## What the bot needs

```toml
# zaun-bot.toml
permissions = ["VIEW_CHANNEL", "SEND_MESSAGES", "CONNECT", "SPEAK"]

[capabilities]
voice = true                       # join voice channels and play audio
network = ["music.example.org"]    # where play_url may fetch from
```

- `voice` is a capability the owner grants, within the operator's ceiling
  (`[bots] allow_voice`, on by default). Every member can see it on the bot card.
- `CONNECT` and `SPEAK` apply exactly as for members, per channel. A bot without `SPEAK` (or
  server-muted) stays in the channel and its player pauses itself.
- `play_url` fetches through the bot's `network` grant, with the same checks as
  [`http`](storage-timers-http.md): `https://` only, no private addresses, no redirects. The
  server learns the host's network address.
- A media server beside the host (for example a resolver that turns a search into an audio
  stream on `127.0.0.1:8787`) needs `local_network = ["127.0.0.1:8787"]` instead; those URLs
  may be `http://`. Only the operator can allow it ([manifest](manifest.md)).

## Audio sources

Nothing is transcoded. Audio is **Opus**, the codec every Zaun client plays:

| Source | Call | Notes |
|---|---|---|
| An `https://` Ogg Opus file or stream (`.opus`, `.ogg` holding Opus) | `Voice::play_url`, `Voice::enqueue_url` | Fetched by the host as it plays; ≤ 128 MiB |
| An `https://` WebM Opus file or stream (`audio/webm`: Opus in WebM/Matroska, YouTube's itag 251) | `Voice::play_url`, `Voice::enqueue_url` | **Needs host support** (demuxing only, no transcoding); elsewhere a `TrackError`. Same limits |
| Ogg Opus bytes the bot holds | `Voice::play_ogg` | ≤ 16 MiB per call |
| Opus packets the bot makes | `Voice::start_stream`, `Voice::push_opus`, `Voice::end_stream` | 2.5–120 ms per packet, ≤ 1 000 bytes; `BUSY` past 3 s buffered |

WebM Opus is what `yt-dlp -f 251` (or `bestaudio[acodec=opus]`) gives. The Opus packets
inside are the same as in Ogg, so the host only unpacks the container, as for Ogg. On a host
without WebM support the track fails with `TrackError`. Have the media server repackage it
instead, which is fast because nothing is re-encoded:

```sh
ffmpeg -i in.webm -c:a copy -f ogg out.opus      # container only; the audio is untouched
```

To play MP3, FLAC or anything else, convert it to Opus once, before publishing it:

```sh
ffmpeg -i song.flac -c:a libopus -b:a 128k -vbr on -frame_duration 20 song.opus
```

A bot that synthesises audio (text to speech, tones) encodes Opus itself and pushes packets:

```rust
Voice::start_stream(Some("Announcement"))?;
for chunk in opus_packets.chunks(25) {            // 25 × 20 ms = 0.5 s per call
    loop {
        match Voice::push_opus(chunk) {
            Ok(_buffered_ms) => break,
            Err(e) if e.code == "BUSY" => { /* try again on the next timer */ break }
            Err(e) => return Err(e.into()),
        }
    }
}
Voice::end_stream();
```

TypeScript: `client.voice.play({ pushed: true, title: 'Announcement' })`, then
`client.voice.push(packets)` (returns the ms buffered; throws `ZaunError` `BUSY` past 3 s) and
`client.voice.endStream()`. Ogg Opus bytes the bot holds: `client.voice.play({ ogg: bytes })`.

## Joining the caller

Every member record says which voice channel the member is in (`member.voice().channel_id()`
in Rust, `member.voice.channelId` in TypeScript), if the bot can see that channel. For an
interaction's invoker it is always filled, so `/play` can follow the caller instead of asking
for `/join`:

```rust
if Voice::state().channel.is_none() {
    let Some(channel) = cmd.member().voice().channel_id() else {
        return Err("Join a voice channel first.".into());   // answered ephemerally
    };
    Voice::join(channel)?;
}
```

`member.voice()` also moderates other members in voice (zaun:bot 1.1): `set_mute`,
`set_deaf`, `set_channel`, `disconnect`.

```ts
if (!client.voice.state().channel) {
  const channel = interaction.member.voice.channelId;
  if (!channel) throw new UserError('Join a voice channel first.');   // answered ephemerally
  client.voice.join(channel);
}
```

## Queue and state

`play_*` replaces the current track; `enqueue_url` adds to the queue (≤ 100 tracks). The queue
can be edited while it plays (indexes are 0-based; index 0 plays next):

| Rust | TypeScript | Does |
|---|---|---|
| `Voice::remove(i)` | `client.voice.remove(i)` | removes a queued track, returns its title; `NOT_FOUND` past the end |
| `Voice::move_track(from, to)` | `client.voice.moveTrack(from, to)` | moves a queued track; the ones between shift |
| `Voice::shuffle()` | `client.voice.shuffle()` | random order; the current track plays on |
| `Voice::clear_queue()` | `client.voice.clearQueue()` | empties the queue; the current track plays on (`stop` ends it too) |
| `Voice::set_loop(LoopMode::Track)` | `client.voice.setLoop('track')` | `Off`, `Track` (repeat it) or `Queue` (requeue each track at the end); `Off` on join |

These need a host with WIT 0.2.0 queue control. Others answer `UNSUPPORTED`
(`e.is_unsupported()` in Rust, `e.isUnsupported()` on a TS `ZaunError`): tell the member and
keep the older commands working, as the music examples do.

### Position, length and seeking

`Voice::state()` also tells how far the current track has played (`position_ms`) and how long it
is (`duration_ms`, `None` for live streams and pushed audio), enough for a progress bar:

```rust
let s = Voice::state();
let bar = progress_bar(s.position_ms, s.duration_ms);   // see examples/rust/music/src/player.rs
Voice::seek(90_000)?;                                    // jump to 1:30
```

```ts
const s = client.voice.state();                          // positionMs and durationMs are numbers
client.voice.seek(90_000);
```

`seek` answers `UNSUPPORTED` for live streams and pushed audio, and on hosts that cannot seek;
past the end, the track ends.

### Volume

```rust
match Voice::set_volume(150) {                           // 0-200 %, 100 on join
    Err(e) if e.is_unsupported() => note(cmd, "This host can't change the volume yet."),
    other => { /* ... */ }
}
```

```ts
client.voice.setVolume(150);                             // ZaunError UNSUPPORTED until the host can
```

Changing the volume means decoding and re-encoding the Opus audio, and today's hosts have no
Opus encoder, so they answer `UNSUPPORTED`. Call it anyway: the same bot gets working volume
when its host gains an encoder, with no rebuild. Above 200 is `BAD_REQUEST` (detail `percent`),
checked by the SDK.

### State

`Voice::state()` answers the channel, the player's status (`Idle`, `Playing`, `Paused`, or
`AutoPaused` while nobody can hear), the current title, the queued titles, the `loop_mode` and
the `participants`: everyone else in the bot's channel. An empty list means the bot is alone, which
is the usual moment to leave:

```rust
VoiceEvent::MemberLeft(_) if Voice::state().participants.is_empty() => Voice::leave(),
```

```ts
client.on('voiceMemberLeave', () => {
  if (client.voice.state().participants.length === 0) client.voice.leave();
});
```

## Low-level audio

The player above plays tracks the host fetches. A bot that makes its own sound (a synthesiser,
text to speech, a mixer, a format it decodes itself) writes the audio instead, through the
`audio` stream:

```rust
use zaun_bot::Audio;

Audio::open_pcm(48_000, 1, Some("Announcement"))?;   // 16-bit PCM; the host encodes it to Opus
Audio::write_pcm(&samples)?;                          // returns the ms buffered; BUSY past 3 s
// ... on VoiceEvent::AudioLow(_), write the next chunk ...
Audio::close(true);                                   // after the buffer has played
```

```ts
client.audio.open({ format: { pcm: { sampleRate: 48000, channels: 1 } }, lowWaterMs: 200 });
client.audio.writePcm(samples);                       // an Int16Array; BUSY past 3 s
client.on('audioLow', () => client.audio.writePcm(nextChunk()));
client.audio.close();                                 // drains first; close(false) stops at once
```

| Call | Does |
|---|---|
| `open` (Rust also `open_opus`, `open_pcm`) | opens the stream in the bot's channel and **pauses the player**; `CONFLICT` without a channel or with a stream open |
| `write_opus` / `writeOpus` | Opus packets the bot encoded (2.5–120 ms, ≤ 1 000 bytes each) |
| `write_pcm` / `writePcm` | interleaved 16-bit samples at 8, 12, 16, 24 or 48 kHz, mono or stereo |
| `buffered_ms` / `bufferedMs` | the audio written and not yet played |
| `clear` | drops the buffer at once (to interrupt speech); the stream stays open |
| `close(drain)` | closes after the buffer played, or at once; **the player resumes** |

- **Pacing.** The host buffers up to 3 s (`BUSY` beyond). When less than the low-water mark
  (default 200 ms) is left it sends `AudioLow(buffered_ms)` (TS `audioLow`), once per write.
  Write about 0.5 s each time and the audio never gaps, with no timers.
- `AudioClosed` (TS `audioClose`) follows every close, and the stay ending.
- **PCM needs an Opus encoder in the host**, like volume: hosts without one answer
  `UNSUPPORTED` to `open` with a PCM format. Opus packets work wherever voice works (the
  pushed-track API, `Voice::start_stream` and `push_opus`, stays too).
- Output only. Bots never receive members' audio, so no bot can listen or record.

`/tone` in the music examples writes a sine wave this way.

## Events

Implement `EventHandler::voice_event(ctx, event)` (Rust), or listen in TypeScript (`client.on(…)`) to `voiceEvent` (every one) or
`trackStart`, `trackEnd`, `trackError`, `voiceMemberJoin`, `voiceMemberLeave`, `voiceEnd`,
`queueEnd`, `audioLow`, `audioClose`:

| Event | When |
|---|---|
| `TrackStart(title)` / `TrackEnd(title)` | a track starts; it played out, was skipped, stopped, or failed |
| `TrackError(text)` | a track could not be fetched or read (the text names no URL) |
| `MemberJoined(id)` / `MemberLeft(id)` | someone joined or left the bot's channel |
| `Ended(reason)` | the bot's stay ended: it left, was moved or disconnected by a moderator, or the host or relay went away |
| `QueueEnded` (TS `queueEnd`) | the last track played out with nothing queued and no loop; not after `stop` or `leave` |
| `AudioLow(ms)` (TS `audioLow`) | the low-level audio stream is running low: write more |
| `AudioClosed` (TS `audioClose`) | the low-level audio stream closed |

## How it works

The host runs a voice participant for the bot (`zaun-voice`, the same code a member's client
runs): it publishes the bot's post-quantum key package (X-Wing, signed with the bot member's
key), wraps a fresh SFrame key to each listener on every join and leave, and sends each Opus
packet sealed with SFrame through WebRTC and the host's TURN relay. Listeners' clients need
nothing new: to them the bot is a member speaking. The host keeps the bot member's secret only
to sign these keys. Incoming audio is never decrypted: a bot joins deafened.

## Not yet

- **Volume** (`set_volume`, in the WIT since 0.2.0) and formats other than Opus: both need an
  Opus encoder in the host; until then `set_volume` answers `UNSUPPORTED`. (WebM Opus is Opus,
  so it needs a demuxer, not an encoder.)
- **Listening** (speech recognition, recording): the bot joins deafened, and no import delivers
  incoming audio. The low-level `audio` stream is output only, on purpose: hearing members
  would make a bot a new listener, which needs its own capability and a notice to members.
