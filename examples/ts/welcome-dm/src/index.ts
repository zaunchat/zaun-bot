// Welcomes every new member with a direct message, answers what they write back, answers a
// mention in a channel by mentioning its author back, and offers `/dm-me` to open the
// conversation on demand.
import { Bot, SlashCommandBuilder, ZaunError, userMention } from '@zaun/bot';

const bot = new Bot();
let greeted = 0;

bot.on('ready', (me) => bot.log.info(`welcome bot ${me.memberId} is up`));

bot.on('memberAdd', (member) => {
  if (member.bot) return;
  try {
    member.send(`Welcome, ${member.displayName}! Reply here if you have a question, or type \`rules\` to see them.`);
    greeted += 1;
  } catch (e) {
    // The member turned DMs from bots off: respect it.
    bot.log.info(`no welcome DM for ${member.memberId}: ${e instanceof ZaunError ? e.code : e}`);
  }
});

bot.on('messageCreate', (message, ctx) => {
  if (ctx.isMe(message.authorId)) return;
  if (!message.isDM) {
    // In a channel, answer whoever mentions the bot (by name or by one of its roles; not
    // `@everyone`), and mention them back so they are notified.
    if (ctx.mentionsMe(message) && !message.mentions.everyone) {
      const author = message.authorId;
      message.reply({ content: `Hi ${userMention(author)}! Use /dm-me to talk in private.`, mentions: { members: [author] } });
    }
    return;
  }
  const answer = message.content.trim().toLowerCase() === 'rules'
    ? '1. Be kind. 2. No spam. 3. Have fun.'
    : 'Thanks! A moderator will read this soon.';
  message.reply(answer);
});

bot.command(new SlashCommandBuilder().setName('dm-me').setDescription('Get a direct message from the welcome bot'), (i) => {
  try {
    i.member.send('Hi! What can I help you with?');
    i.reply({ content: 'Check your direct messages.', ephemeral: true });
  } catch {
    i.reply({ content: "I can't message you: you have direct messages from bots turned off.", ephemeral: true });
  }
});

bot.command(new SlashCommandBuilder().setName('greeted').setDescription('How many members I welcomed'), (i) => {
  i.reply({ content: `I welcomed ${greeted} member(s) since I started.`, ephemeral: true });
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
