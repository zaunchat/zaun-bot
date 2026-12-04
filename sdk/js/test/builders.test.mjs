import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  ActionRowBuilder, ButtonBuilder, ButtonStyle, ContainerBuilder, ContextMenuCommandBuilder,
  ApplicationCommandType, EmbedBuilder, LabelBuilder, ModalBuilder, PermissionFlagsBits,
  SectionBuilder, SeparatorBuilder, SlashCommandBuilder, StringSelectMenuBuilder, TextDisplayBuilder,
  TextInputBuilder, TextInputStyle, ThumbnailBuilder, UserSelectMenuBuilder, ZaunValidationError,
} from '../dist/index.js';

test('slash command with options, choices and permissions', () => {
  const c = new SlashCommandBuilder().setName('poll').setDescription('Start a poll')
    .addStringOption((o) => o.setName('question').setDescription('What to ask').setRequired(true).setMinLength(1).setMaxLength(80))
    .addIntegerOption((o) => o.setName('hours').setDescription('How long').addChoices({ name: 'one', value: 1 }, { name: 'two', value: 2 }))
    .setDefaultMemberPermissions(PermissionFlagsBits.ManageMessages)
    .toWit();
  assert.equal(c.kind, 'chat-input');
  assert.equal(c.options.length, 2);
  assert.equal(c.options[0].tag, 'value-option');
  assert.equal(c.options[0].val.kind, 'string');
  assert.equal(c.options[0].val.maxLength, 80);
  assert.deepEqual(c.options[1].val.choices[1].value, { tag: 'integer', val: 2n });
  assert.equal(c.defaultMemberPermissions, 1n << 18n);
});

test('sub-commands and groups', () => {
  const c = new SlashCommandBuilder().setName('config').setDescription('Settings')
    .addSubcommand((s) => s.setName('show').setDescription('Show'))
    .addSubcommandGroup((g) => g.setName('role').setDescription('Roles').addSubcommand((s) => s.setName('add').setDescription('Add')
      .addRoleOption((o) => o.setName('role').setDescription('Which').setRequired(true))))
    .toWit();
  assert.deepEqual(c.options.map((o) => o.tag), ['sub-command', 'group']);
  assert.equal(c.options[1].val.subCommands[0].options[0].kind, 'role');
});

test('command rules are checked', () => {
  assert.throws(() => new SlashCommandBuilder().setName('Ping'), ZaunValidationError);
  assert.throws(() => new SlashCommandBuilder().setName('a').setDescription('d')
    .addStringOption((o) => o.setName('x').setDescription('d'))
    .addStringOption((o) => o.setName('y').setDescription('d').setRequired(true)).toWit(), /required options come first/);
  assert.throws(() => new SlashCommandBuilder().setName('a').setDescription('d')
    .addBooleanOption((o) => o.setName('x').setDescription('d').setAutocomplete()).toWit(), /only on string/);
  const user = new ContextMenuCommandBuilder().setName('Show Profile').setType(ApplicationCommandType.User).toWit();
  assert.equal(user.kind, 'user');
  assert.equal(user.description, '');
});

test('buttons and rows', () => {
  const row = new ActionRowBuilder().addComponents(
    new ButtonBuilder().setCustomId('yes').setLabel('Yes').setStyle(ButtonStyle.Success),
    new ButtonBuilder().setURL('https://zaun.example/docs').setLabel('Docs'),
  ).toWit();
  assert.equal(row.components[0].val.style, 'success');
  assert.equal(row.components[1].val.style, 'link');
  const six = Array.from({ length: 6 }, (_, i) => new ButtonBuilder().setCustomId(`b${i}`).setLabel('x'));
  assert.throws(() => new ActionRowBuilder().addComponents(...six).toWit(), /1–5 buttons/);
  assert.throws(() => new ButtonBuilder().setURL('http://e.org'), /https/);
  assert.throws(() => new ButtonBuilder().setCustomId('x'.repeat(101)), /1–100 bytes/);
  assert.throws(() => new ButtonBuilder().setCustomId('a').toWit(), /label or an emoji/);
  const select = new StringSelectMenuBuilder().setCustomId('s').addOptions({ label: 'A', value: 'a' });
  assert.throws(() => new ActionRowBuilder().addComponents(select, new ButtonBuilder().setCustomId('b').setLabel('b')).toWit(), /one select/);
  assert.equal(new UserSelectMenuBuilder().setCustomId('u').setDefaultUsers('M1').toWit().kind, 'user');
});

test('components V2 layout', () => {
  const box = new ContainerBuilder().setAccentColor('#5865F2')
    .addTextDisplayComponents(new TextDisplayBuilder().setContent('# Hello'))
    .addSeparatorComponents(new SeparatorBuilder())
    .addSectionComponents(new SectionBuilder()
      .addTextDisplayComponents(new TextDisplayBuilder().setContent('Pick'))
      .setThumbnailAccessory(new ThumbnailBuilder().setMedia('A1')))
    .toWit();
  assert.equal(box.accentColor, 0x5865f2);
  assert.deepEqual(box.components.map((c) => c.tag), ['text-display', 'separator', 'section']);
  assert.throws(() => new SectionBuilder().addTextDisplayComponents(new TextDisplayBuilder().setContent('x')).toWit(), /accessory/);
});

test('modals', () => {
  const m = new ModalBuilder().setCustomId('fb').setTitle('Feedback')
    .addTextInput('Subject', new TextInputBuilder().setCustomId('subject').setStyle(TextInputStyle.Short).setMaxLength(80))
    .addLabelComponents(new LabelBuilder().setLabel('Body').setComponent(new TextInputBuilder().setCustomId('body').setStyle(TextInputStyle.Paragraph)))
    .toWit();
  assert.equal(m.components.length, 2);
  assert.equal(m.components[1].val.component.val.style, 'paragraph');
  assert.throws(() => new ModalBuilder().setCustomId('x').setTitle('t'.repeat(46)), /1–45/);
  assert.throws(() => new ModalBuilder().setCustomId('x').setTitle('Empty').toWit(), /1–5 entries/);
});

test('embeds', () => {
  const e = new EmbedBuilder().setTitle('T').setURL('https://e.org').setColor(0xff0000)
    .addFields({ name: 'a', value: 'b', inline: true }).setTimestamp(5).toWit();
  assert.equal(e.timestamp, 5n);
  assert.equal(e.fields[0].inline, true);
  assert.throws(() => new EmbedBuilder().toWit(), /show something/);
  assert.throws(() => new EmbedBuilder().setURL('https://e.org').setDescription('d').toWit(), /needs a title/);
});
