// `/ping` → "pong", in TypeScript. Shows "Listening to /ping" as its activity.
import { Activity, Client, SlashCommandBuilder } from '@zaun/bot';

const client = new Client();

client.on('init', (c) => c.presence.set('online', Activity.listening('/ping')));

client.commands.add(
  new SlashCommandBuilder().setName('ping').setDescription('Check that the bot is alive'),
  async (interaction) => {
    await interaction.reply('pong 🏓');
  },
);

export default client;
