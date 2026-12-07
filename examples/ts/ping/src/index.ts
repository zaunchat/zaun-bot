// `/ping` → "pong", in TypeScript. Shows "Listening to /ping" as its activity.
import { Activity, Bot, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();

bot.on('init', () => bot.presence.set('online', Activity.listening('/ping')));

bot.command(
  new SlashCommandBuilder().setName('ping').setDescription('Check that the bot is alive'),
  (interaction) => {
    interaction.reply('pong 🏓');
  },
);

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
