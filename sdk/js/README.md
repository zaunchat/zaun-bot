# @zaun/bot

The TypeScript SDK for [Zaun](https://github.com/zaunchat/zaun-community) bots: signed WebAssembly
components that run **inside the community's own zaun-host**, in a sandbox, with only the
permissions and abilities the owner granted. The API is a `Client` with events, objects,
managers and builders.

```ts
import { Client, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.on('messageCreate', async (message) => {
  if (message.content === '!ping') await message.reply('pong');
});

client.commands.add(new SlashCommandBuilder().setName('ping').setDescription('Pong'), (interaction) =>
  interaction.reply('pong 🏓'));

export default client;
```

Build it into a component with [`zbot`](https://github.com/zaunchat/zaun-bot#install-zbot):

```sh
zbot new mybot --lang ts && cd mybot && npm install
zbot build && zbot pack --unsigned
```

- Guide: [Getting started (TypeScript)](https://github.com/zaunchat/zaun-bot/blob/main/docs/getting-started-ts.md)
- Migrating a bot: [what replaces what](https://github.com/zaunchat/zaun-bot/blob/main/docs/migrating.md)
- The objects (`Client`, `Message`, `GuildMember`, channels, roles, managers): [the object layer](https://github.com/zaunchat/zaun-bot/blob/main/docs/objects.md)
- Events (`client.on('messageCreate' | 'guildMemberAdd' | …, …)`): [events](https://github.com/zaunchat/zaun-bot/blob/main/docs/events.md)
- Direct messages (`member.send`, `user.createDM`): [direct messages](https://github.com/zaunchat/zaun-bot/blob/main/docs/direct-messages.md)
- Music in voice channels (`client.voice.join`, `play`, `enqueue`, …): [voice and music](https://github.com/zaunchat/zaun-bot/blob/main/docs/voice-and-music.md)
- Status, activity and custom status text (`client.presence.set`, `Activity.listening(…)`, `setStatusText`): [presence and status](https://github.com/zaunchat/zaun-bot/blob/main/docs/presence.md)
- Helpers (`Permissions`, `escapeMarkdown`, `parseDuration`, `Rng`, `makeCustomId`, `Store`, `Scheduler`, `Pages`), sub-commands, guards and `UserError`: [SDK helpers](https://github.com/zaunchat/zaun-bot/blob/main/docs/sdk-helpers.md)
- The typed wrapper of every host function, on plain records: `@zaun/bot/raw`
- Components, modals, embeds, storage, timers, HTTP: the [docs](https://github.com/zaunchat/zaun-bot/tree/main/docs)

The package ships the `zaun:bot` WIT (`wit/`) that `zbot build` compiles against, and its type
declarations (`dist/generated/`) come from that WIT with `jco guest-types`.

Licence: MIT OR Apache-2.0.
