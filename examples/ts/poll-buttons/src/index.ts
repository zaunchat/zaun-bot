// `/poll question` posts a yes/no poll; buttons update the counts in place.
// Votes live in the instance (lost on restart); a real bot would use `bot.storage`.
import { ActionRowBuilder, Bot, ButtonBuilder, ButtonStyle, EmbedBuilder, SlashCommandBuilder } from '@zaun/bot';

const bot = new Bot();
/** Voters per question. */
const votes = new Map<string, { yes: Set<string>; no: Set<string> }>();

function render(question: string) {
  const v = votes.get(question) ?? { yes: new Set<string>(), no: new Set<string>() };
  return {
    embeds: [new EmbedBuilder().setTitle(question).addFields(
      { name: 'Yes', value: String(v.yes.size), inline: true },
      { name: 'No', value: String(v.no.size), inline: true },
    )],
    components: [new ActionRowBuilder().addComponents(
      new ButtonBuilder().setCustomId(`yes:${question}`).setLabel('Yes').setEmoji('👍').setStyle(ButtonStyle.Success),
      new ButtonBuilder().setCustomId(`no:${question}`).setLabel('No').setEmoji('👎').setStyle(ButtonStyle.Danger),
    )],
  };
}

bot.command(
  new SlashCommandBuilder().setName('poll').setDescription('Start a yes/no poll')
    .addStringOption((o) => o.setName('question').setDescription('What to ask').setRequired(true).setMinLength(1).setMaxLength(80)),
  (interaction) => {
    if (!interaction.isChatInputCommand()) return;
    const question = interaction.options.getString('question', true);
    votes.set(question, { yes: new Set(), no: new Set() });
    interaction.reply(render(question));
  },
);

bot.component((id) => id.startsWith('yes:') || id.startsWith('no:'), (interaction) => {
  const [choice, ...rest] = interaction.customId.split(':');
  const question = rest.join(':');
  const v = votes.get(question) ?? { yes: new Set<string>(), no: new Set<string>() };
  v.yes.delete(interaction.userId);
  v.no.delete(interaction.userId);
  (choice === 'yes' ? v.yes : v.no).add(interaction.userId);
  votes.set(question, v);
  interaction.update(render(question));
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
