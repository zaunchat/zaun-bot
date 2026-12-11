# Getting started (TypeScript)

> **Not available yet.** `@zaun/bot` is not published to npm, so `npm install` in a new
> project fails, and a TypeScript bot cannot be built, released or published with the steps
> below. Use the Rust SDK until the package is published. Inside the zaun-bot repository,
> the examples build against `sdk/js` directly.

`@zaun/bot` is the TypeScript SDK. Its API is a `Client` whose events carry
messages, members and channels that act on themselves, builders such as `SlashCommandBuilder`,
`ButtonBuilder` and `ModalBuilder`, and interactions with `reply`, `deferReply`, `showModal` and
`followUp`. Your bot is bundled with esbuild and compiled with jco into a WebAssembly component
that runs inside the community's own zaun-host.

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
import { Client, EmbedBuilder, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.commands.add(
  new SlashCommandBuilder()
    .setName('weather')
    .setDescription('Weather for a city')
    .addStringOption((o) => o.setName('city').setDescription('Which city').setRequired(true).setAutocomplete()),
  async (interaction) => {
    const city = interaction.options.getString('city', true);
    await interaction.reply({ embeds: [new EmbedBuilder().setTitle(`Weather in ${city}`).setDescription('☀️ 24 °C')] });
  },
  {
    cooldown: 5_000,
    autocomplete: (interaction) => {
      const typed = interaction.options.getFocused().toLowerCase();
      const cities = ['Amsterdam', 'Berlin', 'Cairo', 'Dubai'].filter((c) => c.toLowerCase().startsWith(typed));
      return interaction.respond(cities.map((c) => ({ name: c, value: c })));
    },
  },
);

client.on('ready', (c) => c.log.info('weather bot started'));

// The host calls the client's world functions: `zbot build` exports them from this default export.
export default client;
```

- `client.commands.add(builder, execute, options?)` registers a command; the commands go to the
  host when the bot starts (`client.commands.deploy()` replaces them while it runs). `options`
  holds `autocomplete` and the guards: `cooldown` (ms per member), `botNeeds` (permissions the
  bot needs in the channel), `roles` (the member needs one of them) and `check`. A refused guard
  answers the invoker privately and the handler does not run.
- `client.commands.subcommand('tickets open', execute, guards?)` handles one sub-command; the
  longest matching path wins, and the command's own `execute` catches the rest.
- `client.components.add(customId, handler, guards?)` and `client.modals.add(customId, handler,
  guards?)` route clicks and modal submits. A custom id ending in `:` matches as a prefix
  (`'vote:'` matches `'vote:yes'`); a `RegExp` or a function works too.
- `throw new UserError('Pick a text channel.')` in a handler answers the invoker privately with
  those words. Any other error answers "Something went wrong." (or a sentence for a host
  refusal) and reaches `client.on('error', …)` and the log.
- `client.on('messageCreate' | 'guildMemberAdd' | 'interactionCreate' | 'timer' | 'error' | …)`
  listens to everything else (see `ClientEvents`). Community events arrive only when the
  manifest's `events` asks for them ([events.md](events.md)). `ready` sets `client.user`.
- What the events carry acts on itself: `message.reply`, `member.send`, `member.roles.add`,
  `channel.send`, … These return `Promise`s; a host refusal rejects with `ZaunAPIError`
  (a `ZaunError { code, detail, retryAfterMs }`). See [The object layer](objects.md).
- On the client: `client.community` (members, channels, roles, bans, invites, emojis,
  stickers, AutoMod rules), `client.voice` (music in voice channels,
  [voice-and-music.md](voice-and-music.md)), `client.audio`, `client.presence`,
  `client.storage`, `client.timers`, `client.http`, `client.log`, `client.config`,
  `client.onReview` ([review.md](review.md)).
- `@zaun/bot/raw` has the typed wrapper of every host function (`messages.send`,
  `roles.create`, …), taking and returning plain records, for a call the objects lack.
- Builders check the protocol's limits (custom ids ≤ 100 bytes, ≤ 5 buttons per row, modal
  titles ≤ 45, …) and throw `ZaunValidationError` before anything reaches the host.

### Timing and async

Answer every interaction within **3 seconds**: `reply`, `showModal`, `update`, or
`deferReply()` followed later by `editReply(..)`. The host defers for you 2.5 s after an
interaction arrives if the bot has not answered, but one handler runs at a time, so a slow handler
holds up the bot's other events, and an interaction queued behind it may be deferred before its
handler starts.

Handlers may be `async`. Host calls are synchronous, so `await` on them, or on promises that are
already resolved, finishes inside the same call. Two things do **not** work:

- `setTimeout` / `setInterval` never fire between calls: use `client.timers.after(ms, tag)` and
  `client.on('timer', …)` (or a `Scheduler`, which survives restarts).
- An autocomplete handler must call `interaction.respond(..)` **before** its first `await`: the
  choices are returned when the handler returns.

There is no `fetch`; use `client.http.fetch(url)` to hosts in the bot's `network` grant.

Members: `message.author.bot`, and `client.community.members.isBot(id)`, `displayName(id)`,
`hasRole(id, roleId)`, answer from the client's member cache, with no host call on a host that
hands over each message's author ([members](members.md)). Don't keep a cache of your own.

## 4. Build, pack, inspect

```sh
zbot build                     # esbuild src/index.ts → jco componentize → target/bot.wasm
zbot pack --unsigned           # <app_id>-<version>.zbot
zbot inspect *.zbot            # what it is and what it asks for, in plain words
```

A TypeScript bot's component is about 24 MB, because the JavaScript engine (StarlingMonkey) is
inside it. A host compiles it once (about 10–15 s) and caches the result; warm calls take tens of
microseconds. jco is run with `--disable http --disable fetch-event`, because a Zaun host gives
bots no `wasi:http` (network goes through `client.http`).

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
`examples/ts/welcome-dm` (member events and direct messages), `examples/ts/music` (voice
channels, a queue and buttons) and `examples/ts/word-filter` (`onReview` and member names).
