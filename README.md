# zaun-bot

[![CI](https://github.com/zaunchat/zaun-bot/actions/workflows/ci.yml/badge.svg)](https://github.com/zaunchat/zaun-bot/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zaunchat/zaun-bot?include_prereleases)](https://github.com/zaunchat/zaun-bot/releases)

**Bots you own.** A Zaun bot is not someone else's service that you invite into your
community. It is a small, signed WebAssembly component that runs **inside your own
`zaun-host`**, in a sandbox, with exactly the permissions you granted, and nothing more.

- **Yours.** Only whoever controls the host installs, updates, grants and removes bots. No
  third party receives your community's messages.
- **Sandboxed.** A bot has no files, no environment and no sockets. Memory and CPU are capped
  per call. "No internet" is the default and a real guarantee.
- **Transparent.** Every member sees a BOT badge and can read each bot's card: its permissions,
  whether it can read messages, and which internet hosts (if any) it may contact.
- **Fast.** The bot talks to the community engine in-process. There are no SimpleX round trips
  between bot and host; a warm Rust handler call costs well under a microsecond.
- **Familiar.** Slash, user and message commands, buttons, selects, Components V2 layouts,
  modals, ephemeral replies, deferrals and follow-ups; objects that act on their own (`msg.reply("pong")?`,
  `member.roles().add(id)?`, `cmd.reply(..)?`), events (`message_create`, `member_add`, …) and
  direct messages.

> Status: **alpha**. The WIT interface, the Rust and TypeScript SDKs, the examples and every
> `zbot` command work today, and so does the host side (`zaun-bot-runtime` in
> [zaun-community](https://github.com/zaunchat/zaun-community)). Packages are signed with
> publisher keys. Bot registries are new: `zbot release` and `zbot submit` are ready, and the
> registries themselves are being set up. See [the roadmap](#roadmap).

## Install `zbot`

Download it for Linux (static), macOS or Windows from the
[releases](https://github.com/zaunchat/zaun-bot/releases) and check the `.sha256` beside it, or
build it:

```sh
cargo install --git https://github.com/zaunchat/zaun-bot zbot
```

Each release also carries the example bots as `.zbot` packages and the WIT package.

| Command | What it does |
|---|---|
| `zbot new` / `zbot build` | create a bot project, compile it to a component |
| `zbot check` | check the manifest with the host's rules |
| `zbot pack` / `zbot inspect` | pack and sign a `.zbot` package; show what it asks for |
| `zbot keygen` / `zbot sign` / `zbot verify` | make a publisher key; sign a package; run a registry's package checks |
| `zbot release` / `zbot submit` | prepare a signed release; add it to a registry |

See the [zbot reference](docs/zbot-cli.md).

## Publish your bot

Sign it with your own publisher key, upload it to a GitHub release, and submit it to a bot
registry with a pull request:

```sh
zbot keygen                    # once; back the key up
zbot release --source-repo OWNER/NAME --source-rev "$(git rev-parse HEAD)" \
  --repo-id "$(gh api repos/OWNER/NAME --jq .id)"
# upload dist/<app_id>-<version>.zbot to a GitHub release, then, in your fork of the registry:
zbot submit --registry . --package <file> --url <release download URL> --publisher <handle>
```

A registry publishes a signed catalog, and hosts and the Zaun app check it before they install
a listed bot. Read [Publishing to a registry](docs/publishing.md) for every step.

## 60-second quickstart (Rust)

```sh
rustup target add wasm32-wasip2
cargo install --git https://github.com/zaunchat/zaun-bot zbot

zbot new hello && cd hello
zbot build                       # → a WebAssembly component
zbot pack --unsigned             # → com.example.hello-0.1.0.zbot (development package)
zbot inspect com.example.hello-0.1.0.zbot
zbot dev                         # run it in a throwaway local community and chat with it
```

```rust
use zaun_bot::prelude::*;

#[derive(Default)]
struct Hello;

impl EventHandler for Hello {
    fn commands(&mut self, _: &Config) -> Vec<CreateCommand> {
        vec![CreateCommand::new("hello", "Say hello")]
    }

    fn interaction_create(&mut self, _: &Context, interaction: Interaction) -> Result {
        match interaction {
            Interaction::Command(cmd) if cmd.name() == "hello" => {
                let wave = CreateButton::primary("wave", "Wave back").emoji("👋");
                cmd.reply(
                    CreateReply::new()
                        .content("Hello!")
                        .row(CreateActionRow::buttons([wave])),
                )?;
            }
            Interaction::Button(click) if click.custom_id() == "wave" => {
                click.reply(CreateReply::new().content("👋").ephemeral(true))?;
            }
            _ => {}
        }
        Ok(())
    }

    fn member_add(&mut self, _: &Context, member: Member) -> Result {
        member.send(format!("Welcome, {}!", member.display_name))?;
        Ok(())
    }
}

export_bot!(Hello);
```

Every handler gets the bot's `Context` and the objects the event is about; every call is
synchronous and `?` works on it. Read the [Rust quick start](docs/getting-started-rust.md) and
[the object layer](docs/objects.md); the plain host calls are under `zaun_bot::raw`.

Then, on the host: `zaun-host bot install --community <ID> com.example.hello-0.1.0.zbot`
or upload the package from the community settings as the owner.

## 60-second quickstart (TypeScript)

> Not available outside this repository yet: `@zaun/bot` is not published to npm, so
> `npm install` in a new project fails. Use the Rust quickstart above to publish a bot.

```sh
zbot new hello --lang ts && cd hello
npm install
zbot build                       # → target/bot.wasm, a WebAssembly component
zbot pack --unsigned             # → com.example.hello-0.1.0.zbot (development package)
```

```ts
import { ActionRowBuilder, ButtonBuilder, ButtonStyle, Client, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.commands.add(new SlashCommandBuilder().setName('hello').setDescription('Say hello'), (interaction) =>
  interaction.reply({
    content: 'Hello!',
    components: [new ActionRowBuilder().addComponents(
      new ButtonBuilder().setCustomId('wave').setLabel('Wave back').setEmoji('👋').setStyle(ButtonStyle.Primary),
    )],
  }));

client.components.add('wave', (interaction) => interaction.reply({ content: '👋', ephemeral: true }));

export default client;
```

See [Getting started (TypeScript)](docs/getting-started-ts.md) and
[Migrating a bot](docs/migrating.md).

## What a bot can use

| Area | Zaun |
|---|---|
| Slash commands, options (11 types), choices, autocomplete | ✅ |
| User and message context-menu commands | ✅ |
| Replies, ephemeral replies, deferrals, follow-ups, edit/delete original | ✅ |
| Buttons, string/user/role/mentionable/channel selects | ✅ |
| Components V2: section, text display, thumbnail, media gallery, file, separator, container | ✅ |
| Modals: label, text input, selects, file upload, radio group, checkbox group, checkbox | ✅ |
| Embeds | ✅ |
| Mentions of members, roles and `@everyone`: builders, `<@id>` / `<@&id>` helpers, `message.mentions`, `mentions_me` | ✅ explicit (`@everyone` and unmentionable roles need `MENTION_EVERYONE`) |
| Events: messages, reactions, members, channels, roles, typing, presence, DMs | ✅ chosen in the manifest by group |
| Direct messages to members | ✅ capability `dms`; members can turn bot DMs off |
| Message content | privileged capability, visible to every member |
| Key-value storage, timers, HTTPS to granted hosts | ✅ host-provided |
| A helper server beside the host (`local_network`, exact `host:port`, http allowed) | ✅ operator-only; hosts may refuse it |
| Settings the owner fills in (`[config]`: descriptions, defaults, secrets), changed live | ✅ |
| Members and messages with their own actions (`member.send`, `message.reply`, …) | ✅ |
| Voice channels: play Ogg Opus (and, where the host supports it, WebM Opus) files and streams; a queue with remove, move, shuffle, clear and loop; position, seek and volume; join the caller's channel | ✅ capability `voice`, end-to-end encrypted |
| Low-level audio: write Opus packets or PCM yourself, paced by buffer-low events | ✅ capability `voice` (PCM needs an Opus encoder in the host) |
| Presence (online, idle, dnd, invisible), activities (playing, listening, …), custom status | ✅ |
| Webhooks, premium buttons, polls, embedded app activities | ❌ not in Zaun |

Some choices are deliberate: pictures are attachments, never URLs; link buttons are
`https://` only and confirmed by the reader; mentions are explicit (named in `mentions`, never
read from the text; see [docs/mentions.md](docs/mentions.md)); the bot's connection is the
credential (no interaction tokens). See
[docs/migrating.md](docs/migrating.md).

## Languages

| Language | Tier | Status |
|---|---|---|
| Rust (`crates/zaun-bot`) | 1 | works; 75–300 KB components |
| TypeScript / JavaScript (`sdk/js`, `@zaun/bot`) | 1 | **ready**: a `Client`, objects, managers and builders; ~24 MB components (the JavaScript engine is inside), compiled once per host |
| Go | experimental | planned (wit-bindgen-go, wasip1 + adapter) |
| Python | experimental | planned (componentize-py) |

Any language that can build a WebAssembly component for the `zaun:bot/bot` world in
[`wit/`](wit/) works; the WIT files are the contract.

## Repository map

```
wit/                  the zaun:bot WIT world: the source of truth
crates/zaun-bot/      Rust SDK            (MIT OR Apache-2.0)
crates/zbot/          the zbot CLI        (AGPL-3.0-only)
sdk/js/               TypeScript SDK @zaun/bot (MIT OR Apache-2.0)
examples/rust/        ping, poll-buttons, feedback-modal, music, welcome-dm, word-filter
examples/ts/          the same six bots in TypeScript
docs/                 guides and references
```

## Documentation

[Rust quick start](docs/getting-started-rust.md) ·
[Getting started (TypeScript)](docs/getting-started-ts.md) ·
[The object layer](docs/objects.md) · [Upgrading to 0.8](docs/upgrading-0.8.md) ·
[Concepts](docs/concepts.md) · [Manifest](docs/manifest.md) · [Commands](docs/commands.md) ·
[Interactions](docs/interactions.md) · [Components](docs/components.md) ·
[Events](docs/events.md) · [Direct messages](docs/direct-messages.md) ·
[Embeds](docs/embeds.md) · [Mentions](docs/mentions.md) ·
[Storage, timers, HTTP](docs/storage-timers-http.md) ·
[Moderation](docs/moderation.md) ·
[Messages, members and the community](docs/community-data.md) ·
[SDK helpers and routes](docs/sdk-helpers.md) · [Members](docs/members.md) ·
[Voice and music](docs/voice-and-music.md) ·
[Presence and status](docs/presence.md) ·
[Packaging and updates](docs/packaging-and-updates.md) ·
[Publishing to a registry](docs/publishing.md) · [zbot reference](docs/zbot-cli.md) ·
[Migrating a bot](docs/migrating.md) · [Security](docs/security.md) ·
[Limits](docs/limits.md) ·
[Reviewing posts](docs/review.md) ·
[Host requirements](docs/host-requirements.md) ·
[zaun:bot 1.1](docs/zaun-bot-1.1.md)

## Roadmap

- [x] WIT world `zaun:bot@0.6.0`
- [x] Rust SDK with builders and `export_bot!`
- [x] `zbot new`, `build`, `pack --unsigned`, `inspect`
- [x] Host runtime in `zaun-host` (wasmtime, grants, limits)
- [x] TypeScript SDK `@zaun/bot`
- [x] `zbot keygen` / `sign` / `verify` / `check` with composite ML-DSA-65 + Ed25519 publisher keys
- [x] `zbot release` / `submit` for bot registries
- [x] `zbot dev`: run a bot in a throwaway local community with a console, reloading on save
- [x] Voice channels and music (`voice` capability, ADR-0020)
- [x] Typed events and direct messages (`dms` capability)
- [x] WIT 0.2.0: queue control, seeking, members' voice channel, bot configuration,
      `local_network`
- [x] WIT 0.3.0: a channel's `retention`
- [x] WIT 0.4.0: `on-review`, reviewing posts and edits before anyone sees them (`review`
      capability)
- [x] WIT 0.5.0: bans, bulk deletion and purge, the audit log; ban, voice-state and invite
      events; the text before an edit
- [x] WIT 0.6.0: pinning and unpinning messages, a channel's pins (`PIN_MESSAGES`)
- [x] WIT 1.0.0: one additive 1.x world; channels and their overrides
- [x] WIT 1.1.0: roles, voice moderation, AutoMod, invitations, attachment bytes, search,
      reactions, settings, permissions, presences, emoji and stickers, atomic storage,
      streamed HTTP; `zbot pack` writes the minimum 1.x world (needs zaun-host 0.10.0)
- [x] WIT 1.2.0: the `event-members` export: each message's author and reaction's member,
      handed over with the event; a built-in member cache in both SDKs ([members](docs/members.md))
- [x] WIT 1.3.0: end-to-end encrypted channels: `channels.encrypted` and
      `channels.create-encrypted`; bots the host runs get metadata only there and cannot post
      ([concepts](docs/concepts.md#encrypted-channels))
- [x] The object style is the API in both SDKs: `EventHandler` and `zaun_bot::raw` in Rust,
      `Client` and `@zaun/bot/raw` in TypeScript ([upgrading to 0.8](docs/upgrading-0.8.md))
- [ ] Volume and formats other than Opus in the host (the WIT has `set-volume`; needs an Opus
      encoder)
- [ ] Go and Python (experimental)
- [ ] Client UI in Zaun apps: command picker, components, modals, bot cards

## Licence

The WIT interface, the SDKs and the examples are dual-licensed under
[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option, so **your bot may use any
licence**. The `zbot` CLI is [AGPL-3.0-only](crates/zbot/LICENSE) because it links the Zaun
protocol crates, as is the host runtime that executes bots.
