// Welcomes every new member with a direct message, answers what they write back, and offers
// `/dm-me` to open the conversation on demand.
import { Bot, SlashCommandBuilder, ZaunError } from '@zaun/bot';

const bot = new Bot();
let greeted = 0;

bot.on('ready', (me) => bot.log.info(`welcome bot ${me.memberId} is up`));

bot.on('memberAdd', (member, ctx) => {
  if (member.botId) return;
  try {
    ctx.dm(member.memberId, `Welcome, ${member.displayName}! Reply here if you have a question, or type \`rules\` to see them.`);
    greeted += 1;
  } catch (e) {
    // The member turned DMs from bots off: respect it.
    bot.log.info(`no welcome DM for ${member.memberId}: ${e instanceof ZaunError ? e.code : e}`);
  }
});

bot.on('messageCreate', (message, ctx) => {
  if (!message.isDM || ctx.isMe(message.authorId)) return;
  const answer = message.content.trim().toLowerCase() === 'rules'
    ? '1. Be kind. 2. No spam. 3. Have fun.'
    : 'Thanks! A moderator will read this soon.';
  ctx.reply(message, answer);
});

bot.command(new SlashCommandBuilder().setName('dm-me').setDescription('Get a direct message from the welcome bot'), (i) => {
  try {
    bot.messages.dm(i.member.memberId, 'Hi! What can I help you with?');
    i.reply({ content: 'Check your direct messages.', ephemeral: true });
  } catch {
    i.reply({ content: "I can't message you: you have direct messages from bots turned off.", ephemeral: true });
  }
});

bot.command(new SlashCommandBuilder().setName('greeted').setDescription('How many members I welcomed'), (i) => {
  i.reply({ content: `I welcomed ${greeted} member(s) since I started.`, ephemeral: true });
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent } = bot.exports();
