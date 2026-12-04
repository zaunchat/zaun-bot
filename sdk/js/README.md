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

export const { init, onEvent, onInteraction, onAutocomplete, onTimer } = bot.exports();
```

Build it into a component with [`zbot`](https://github.com/zaunchat/zaun-bot#install-zbot):

```sh
zbot new mybot --lang ts && cd mybot && npm install
zbot build && zbot pack --unsigned
```

- Guide: [Getting started (TypeScript)](https://github.com/zaunchat/zaun-bot/blob/main/docs/getting-started-ts.md)
- Coming from discord.js: [mapping table](https://github.com/zaunchat/zaun-bot/blob/main/docs/discord-migration.md)
- Components, modals, embeds, storage, timers, HTTP: the [docs](https://github.com/zaunchat/zaun-bot/tree/main/docs)

The package ships the `zaun:bot` WIT (`wit/`) that `zbot build` compiles against, and its type
declarations (`dist/generated/`) come from that WIT with `jco guest-types`.

Licence: MIT OR Apache-2.0.
