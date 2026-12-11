// Welcomes every new member with a direct message, answers what they write back, answers a
// mention in a channel by mentioning its author back, and offers `/dm-me` to open the
// conversation on demand. Written on the object layer: `Client`, its events and objects.
import { Client, SlashCommandBuilder, ZaunAPIError } from '@zaun/bot';

const client = new Client();
let greeted = 0;

client.on('ready', (c) => c.log.info(`welcome bot ${c.user?.id} is up`));

client.on('guildMemberAdd', async (member) => {
  if (member.user.bot) return;
  try {
    await member.send(`Welcome, ${member.displayName}! Reply here if you have a question, or type \`rules\` to see them.`);
    greeted += 1;
  } catch (e) {
    // The member turned DMs from bots off: respect it.
    client.log.info(`no welcome DM for ${member.id}: ${e instanceof ZaunAPIError ? e.code : e}`);
  }
});

client.on('messageCreate', async (message) => {
  // The bot itself and other bots get no answer (no host call: the client knows the author).
  if (message.author.bot) return;
  if (message.inGuild()) {
    // In a channel, answer whoever mentions the bot (by name or by one of its roles; not
    // `@everyone`), and mention them back so they are notified.
    if (message.mentionsMe() && !message.mentions.everyone) {
      await message.reply({ content: `Hi ${message.author}! Use /dm-me to talk in private.`, allowedMentions: { users: [message.author.id] } });
    }
    return;
  }
  const answer = message.content.trim().toLowerCase() === 'rules'
    ? '1. Be kind. 2. No spam. 3. Have fun.'
    : 'Thanks! A moderator will read this soon.';
  await message.reply(answer);
});

client.commands.add(new SlashCommandBuilder().setName('dm-me').setDescription('Get a direct message from the welcome bot'), async (interaction) => {
  try {
    await interaction.user.send('Hi! What can I help you with?');
    await interaction.reply({ content: 'Check your direct messages.', ephemeral: true });
  } catch {
    await interaction.reply({ content: "I can't message you: you have direct messages from bots turned off.", ephemeral: true });
  }
});

client.commands.add(new SlashCommandBuilder().setName('greeted').setDescription('How many members I welcomed'), (interaction) =>
  interaction.reply({ content: `I welcomed ${greeted} member(s) since I started.`, ephemeral: true }));

export default client;
