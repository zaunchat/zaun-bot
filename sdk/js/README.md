# @zaun/bot

The TypeScript SDK for [Zaun](https://github.com/zaunchat/zaun-community) bots: signed WebAssembly
components that run **inside the community's own zaun-host**, in a sandbox, with only the
permissions and abilities the owner granted. The API follows discord.js.

```ts
import { Bot, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();

bot.command(new SlashCommandBuilder().setName('ping').setDescription('Pong'), (interaction) => {
  interaction.reply('pong 🏓');
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
```

Build it into a component with [`zbot`](https://github.com/zaunchat/zaun-bot#install-zbot):

```sh
zbot new mybot --lang ts && cd mybot && npm install
zbot build && zbot pack --unsigned
```

- Guide: [Getting started (TypeScript)](https://github.com/zaunchat/zaun-bot/blob/main/docs/getting-started-ts.md)
- Coming from discord.js: [mapping table](https://github.com/zaunchat/zaun-bot/blob/main/docs/discord-migration.md)
- Events (`bot.on('messageCreate' | 'memberAdd' | …, (payload, ctx) => …)`): [events](https://github.com/zaunchat/zaun-bot/blob/main/docs/events.md)
- Direct messages (`ctx.dm`, `bot.messages.dm`, `bot.dms`): [direct messages](https://github.com/zaunchat/zaun-bot/blob/main/docs/direct-messages.md)
- Music in voice channels (`bot.voice.join`, `play`, `enqueue`, …): [voice and music](https://github.com/zaunchat/zaun-bot/blob/main/docs/voice-and-music.md)
- Status, activity and custom status text (`bot.presence.set`, `Activity.listening(…)`, `setStatusText`): [presence and status](https://github.com/zaunchat/zaun-bot/blob/main/docs/presence.md)
- Helpers and the framework (`Permissions`, `escapeMarkdown`, `parseDuration`, `Rng`, `makeCustomId`, `Store`, `Scheduler`, `Pages`, `.subcommand(…)`, guards, `UserError`): [SDK helpers](https://github.com/zaunchat/zaun-bot/blob/main/docs/sdk-helpers.md)
- Components, modals, embeds, storage, timers, HTTP: the [docs](https://github.com/zaunchat/zaun-bot/tree/main/docs)

The package ships the `zaun:bot` WIT (`wit/`) that `zbot build` compiles against, and its type
declarations (`dist/generated/`) come from that WIT with `jco guest-types`.

Licence: MIT OR Apache-2.0.
