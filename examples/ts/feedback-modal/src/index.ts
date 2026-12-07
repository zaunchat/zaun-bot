// `/feedback` opens a form; the answer is thanked privately and posted to the channel.
import { Bot, EmbedBuilder, ModalBuilder, SlashCommandBuilder, TextInputBuilder, TextInputStyle } from '@zaun/bot';

const bot = new Bot();

bot.command(new SlashCommandBuilder().setName('feedback').setDescription('Send feedback to the moderators'), (interaction) => {
  interaction.showModal(new ModalBuilder().setCustomId('feedback').setTitle('Feedback')
    .addTextInput('Subject', new TextInputBuilder().setCustomId('subject').setStyle(TextInputStyle.Short).setMinLength(1).setMaxLength(80))
    .addTextInput('What should we know?', new TextInputBuilder().setCustomId('body').setStyle(TextInputStyle.Paragraph)
      .setMinLength(10).setMaxLength(2000).setPlaceholder('Be specific')));
});

bot.modal('feedback', (interaction) => {
  const subject = interaction.fields.getTextInputValue('subject') || '(none)';
  const body = interaction.fields.getTextInputValue('body');
  interaction.reply({ content: 'Thanks — your feedback was posted.', ephemeral: true });
  interaction.followUp(new EmbedBuilder().setTitle(`Feedback: ${subject}`).setDescription(body)
    .setFooter({ text: `from ${interaction.member.displayName}` }));
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
