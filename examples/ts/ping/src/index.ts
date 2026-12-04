// `/ping` → "pong", in TypeScript.
import { Bot, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();

bot.command(
  new SlashCommandBuilder().setName('ping').setDescription('Check that the bot is alive'),
  (interaction) => {
    interaction.reply('pong 🏓');
  },
);

export const { init, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent } = bot.exports();
