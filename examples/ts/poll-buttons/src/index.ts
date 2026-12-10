// `/poll question` posts a yes/no poll; buttons update the counts in place, and its author can
// close it. Votes live in storage (`Store`), so they survive a restart; handlers throw
// `UserError` for anything the voter should read, and the `Bot` answers it ephemerally.
import {
  ActionRowBuilder, Bot, ButtonBuilder, ButtonStyle, Colors, EmbedBuilder, SlashCommandBuilder, Store, UserError,
  makeCustomId, plural, splitCustomId,
} from '@zaun/bot';

interface Poll { question: string; author: string; yes: string[]; no: string[]; closed: boolean }

const bot = new Bot();
const polls = new Store('polls');

function render(id: string, poll: Poll) {
  const button = (name: string, label: string, style: ButtonStyle, ...args: string[]) =>
    new ButtonBuilder().setCustomId(makeCustomId(name, id, ...args)).setLabel(label).setStyle(style).setDisabled(poll.closed);
  return {
    embeds: [new EmbedBuilder().setTitle(poll.question).setColor(poll.closed ? Colors.Gray : Colors.Green).addFields(
      { name: 'Yes', value: plural(poll.yes.length, 'vote', 'votes'), inline: true },
      { name: 'No', value: plural(poll.no.length, 'vote', 'votes'), inline: true },
    )],
    components: [new ActionRowBuilder().addComponents(
      button('vote', 'Yes', ButtonStyle.Success, 'yes').setEmoji('👍'),
      button('vote', 'No', ButtonStyle.Danger, 'no').setEmoji('👎'),
      button('close', 'Close', ButtonStyle.Secondary),
    )],
  };
}

/** The poll a button belongs to. */
function pollOf(customId: string): [string, Poll, string[]] {
  const [id = '', ...rest] = splitCustomId(customId).args;
  const poll = polls.get<Poll>(id);
  if (!poll) throw new UserError('This poll is gone.');
  return [id, poll, rest];
}

bot.command(
  new SlashCommandBuilder().setName('poll').setDescription('Start a yes/no poll')
    .addStringOption((o) => o.setName('question').setDescription('What to ask').setRequired(true).setMinLength(1).setMaxLength(80)),
  (interaction) => {
    if (!interaction.isChatInputCommand()) return;
    const poll: Poll = { question: interaction.options.getString('question', true), author: interaction.userId, yes: [], no: [], closed: false };
    polls.set(interaction.id, poll);
    interaction.reply(render(interaction.id, poll));
  },
).cooldown(10_000);

bot.component('vote:', (interaction) => {
  const [id, poll, [choice]] = pollOf(interaction.customId);
  if (poll.closed) throw new UserError('This poll is closed.');
  poll.yes = poll.yes.filter((m) => m !== interaction.userId);
  poll.no = poll.no.filter((m) => m !== interaction.userId);
  (choice === 'yes' ? poll.yes : poll.no).push(interaction.userId);
  polls.set(id, poll);
  interaction.update(render(id, poll));
});

bot.component('close:', (interaction) => {
  const [id, poll] = pollOf(interaction.customId);
  if (poll.author !== interaction.userId) throw new UserError("Only the poll's author can close it.");
  poll.closed = true;
  polls.set(id, poll);
  interaction.update(render(id, poll));
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
