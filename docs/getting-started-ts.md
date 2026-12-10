# Getting started (TypeScript)

> **Not available yet.** `@zaun/bot` is not published to npm, so `npm install` in a new
> project fails, and a TypeScript bot cannot be built, released or published with the steps
> below. Use the Rust SDK until the package is published. Inside the zaun-bot repository,
> the examples build against `sdk/js` directly.

`@zaun/bot` is the TypeScript SDK. Its API follows discord.js: builders such as
`SlashCommandBuilder`, `ButtonBuilder` and `ModalBuilder`, and interactions with `reply`,
`deferReply`, `showModal` and `followUp`. Your bot is bundled with esbuild and compiled with
jco into a WebAssembly component that runs inside the community's own zaun-host.

## 1. Tools

- Node.js 22 or newer and npm.
- `zbot` (see the README: release binary, or `cargo install --git https://github.com/zaunchat/zaun-bot zbot`).

esbuild and jco are installed into your project by `npm install`; `zbot build` uses those
copies and never downloads anything.

## 2. A new bot

```sh
zbot new weather --lang ts && cd weather
npm install
```

`zaun-bot.toml` is the manifest: what the bot is and what it asks for (see
[manifest.md](manifest.md)). `src/index.ts` is the bot.

## 3. Handlers

```ts
import { Bot, EmbedBuilder, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();

bot.command(
  new SlashCommandBuilder()
    .setName('weather')
    .setDescription('Weather for a city')
    .addStringOption((o) => o.setName('city').setDescription('Which city').setRequired(true).setAutocomplete()),
  (interaction) => {
    if (!interaction.isChatInputCommand()) return;
    const city = interaction.options.getString('city', true);
    interaction.reply({ embeds: [new EmbedBuilder().setTitle(`Weather in ${city}`).setDescription('☀️ 24 °C')] });
  },
  (interaction) => {
    const typed = interaction.options.getFocused().toLowerCase();
    const cities = ['Amsterdam', 'Berlin', 'Cairo', 'Dubai'].filter((c) => c.toLowerCase().startsWith(typed));
    interaction.respond(cities.map((c) => ({ name: c, value: c })));
  },
);

bot.on('ready', () => bot.log.info('weather bot started'));

// The zaun:bot world's exports: the host calls these.
export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
```

- `bot.command(builder, execute, autocomplete?)` registers a command; the commands go to the host
  when the bot starts.
- `bot.component(customId, handler)` and `bot.modal(customId, handler)` route clicks and modal
  submits. A custom id ending in `:` matches as a prefix (`'vote:'` matches `'vote:yes'`); a
  `RegExp` or a function works too.
- `bot.on('interactionCreate' | 'messageCreate' | 'memberAdd' | 'timer' | 'error' | …)` listens to
  everything else (see `BotEvents`).
- Community events (`messageCreate`, `memberAdd`, `messageReactionAdd`, `dmCreate`, …) arrive
  with an `EventContext` (`ctx.reply`, `ctx.react`, `ctx.dm`, …) when the manifest's `events`
  asks for them ([events.md](events.md)). `ready` tells the bot who it is (`bot.me`).
- Host APIs: `bot.messages` (including `bot.messages.dm`), `bot.dms`, `bot.voice` (music in
  voice channels, [voice-and-music.md](voice-and-music.md)), `bot.storage`, `bot.timers`,
  `bot.http`, `bot.community`, `bot.log`.
  Their errors are thrown as `ZaunError { code, detail, retryAfterMs }`.
- Builders check the protocol's limits (custom ids ≤ 100 bytes, ≤ 5 buttons per row, modal
  titles ≤ 45, …) and throw `ZaunValidationError` before anything reaches the host.

The same bot can be written on the object layer instead: a `Client` whose events carry
messages, members and channels that act on themselves, with `Promise`-returning calls and
`export default client` as the entry point. See [The object layer](objects.md).

### Timing and async

Answer every interaction within **3 seconds**: `reply`, `showModal`, `update`, or
`deferReply()` followed later by `editReply(..)`. The host defers for you 2.5 s after an
interaction arrives if the bot has not answered, but one handler runs at a time, so a slow handler
holds up the bot's other events, and an interaction queued behind it may be deferred before its
handler starts.

Handlers may be `async`. Host calls are synchronous, so `await` on them, or on promises that are
already resolved, finishes inside the same call. Two things do **not** work:

- `setTimeout` / `setInterval` never fire between calls: use `bot.timers.after(ms, tag)` and
  `bot.on('timer', …)`.
- An autocomplete handler must call `interaction.respond(..)` **before** its first `await`: the
  choices are returned when the handler returns.

There is no `fetch`; use `bot.http.fetch(url)` to hosts in the bot's `network` grant.

## 4. Build, pack, inspect

```sh
zbot build                     # esbuild src/index.ts → jco componentize → target/bot.wasm
zbot pack --unsigned           # <app_id>-<version>.zbot
zbot inspect *.zbot            # what it is and what it asks for, in plain words
```

A TypeScript bot's component is about 24 MB, because the JavaScript engine (StarlingMonkey) is
inside it. A host compiles it once (about 10–15 s) and caches the result; warm calls take tens of
microseconds. jco is run with `--disable http --disable fetch-event`, because a Zaun host gives
bots no `wasi:http` (network goes through `bot.http`).

Unsigned packages are for development: a host loads them only with `allow_unsigned = true`.
Sign with a publisher key for anything you share: `zbot keygen` once, then `zbot pack` signs.
To list the bot in a registry, see [Publishing to a registry](publishing.md).

## 4b. Try it locally: `zbot dev`

```sh
zbot dev                       # build, run in a throwaway local community, chat with it
```

`zbot dev` builds the bot, packs it unsigned and runs it with `zaun-host dev` in a throwaway
community on your machine: `#general`, `#moderation`, `#voice` (signalling only) and two
members, `you` (the owner) and `tester`. Nothing reaches a SimpleX relay, and the bot gets
everything its manifest asks for (development only). It needs the `zaun-host` binary (from
[zaun-community](https://github.com/zaunchat/zaun-community), run as a separate program): on
`PATH`, `--host <path>` or `ZAUN_HOST_BIN`.

At the console, text is said in the current channel, `/ping` runs a slash command (values in
order, or `option:value`), `#moderation` switches channel, `:as tester` switches member,
`:click 1` presses the first button of the last message, `:submit id=value` answers a modal and
`:help` lists the rest. Replies, embeds and buttons show as text and the bot's log lines are
dimmed. Saving a source file rebuilds the bot and reloads it with its storage kept; a build
error is shown and the running version stays. `--config KEY=VALUE` sets a setting, `--json`
passes the raw JSON-lines protocol through for your own front end.

A TypeScript bot compiles for 10–15 s on each start or reload (`zaun-host dev` keeps no code
cache).

## 5. Install

Only whoever controls the host installs bots: the operator with `zaun-host bot install`, or the
community owner from the community's bot settings. Both show the grant review first. See
[concepts.md](concepts.md).

## Examples

`examples/ts/ping`, `examples/ts/poll-buttons` (buttons updating a message),
`examples/ts/feedback-modal` (a modal, an ephemeral thank-you and a follow-up),
`examples/ts/welcome-dm` (member events and direct messages) and `examples/ts/music` (voice
channels, a queue and buttons).
