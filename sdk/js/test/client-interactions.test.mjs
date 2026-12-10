// Interactions in the object layer: commands, components, modals, autocomplete, errors.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import {
  ButtonInteraction, ChatInputCommandInteraction, GuildMember, MessageFlags, ModalBuilder, PermissionFlagsBits,
  SlashCommandBuilder, TextInputBuilder, TextInputStyle, UserError,
} from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { autocomplete, click, slash, submit } from './fixtures.mjs';
import { member, readyClient, settle } from './client-fixtures.mjs';

beforeEach(() => host.reset());

const kick = () => new SlashCommandBuilder().setName('kick').setDescription('Kick')
  .addUserOption((o) => o.setName('user').setDescription('Who').setRequired(true))
  .setDefaultMemberPermissions(PermissionFlagsBits.KickMembers);

test('a command handler gets a member it can kick, and replies ephemerally', async () => {
  const { client, ex } = readyClient();
  let done;
  client.commands.add(kick(), async (interaction) => {
    assert.ok(interaction instanceof ChatInputCommandInteraction);
    const m = interaction.options.getMember('user');
    assert.ok(m instanceof GuildMember);
    await m.kick('bye');
    done = await interaction.reply({ content: 'done', flags: MessageFlags.Ephemeral });
  });
  assert.equal(ex.init([]).commands[0].defaultMemberPermissions, PermissionFlagsBits.KickMembers);
  const resolved = { members: [member('M2')], roles: [], channels: [], messages: [], attachments: [] };
  ex.onInteraction(slash('kick', [{ name: 'user', kind: 'user', value: { tag: 'id', val: 'M2' }, focused: false }], { resolved }));
  await settle();
  assert.deepEqual(host.last('community.kick').args, ['M2', 'bye']);
  const r = host.last('interactions.respond').args[1];
  assert.equal(r.val.content, 'done');
  assert.equal(r.val.flags.ephemeral, true);
  assert.equal(done.interaction.ephemeral, true);
  assert.equal(client.community.members.cache.get('M1').id, 'M1');
});

test('interactionCreate narrows buttons; update replaces the message', () => {
  const { client, ex } = readyClient();
  let clicked = false;
  client.on('interactionCreate', (i) => {
    if (i.isButton() && i.customId === 'x') {
      assert.ok(i instanceof ButtonInteraction);
      void i.update({ content: 'clicked' });
      clicked = true;
    }
  });
  ex.onInteraction(click('x'));
  assert.ok(clicked);
  assert.equal(host.last('interactions.respond').args[1].tag, 'update-message');
});

test('a failing handler answers the invoker; a UserError shows its words and skips error', async () => {
  const { client, ex } = readyClient();
  const errors = [];
  client.on('error', (e) => errors.push(e));
  client.commands.add(new SlashCommandBuilder().setName('a').setDescription('a'), async () => { throw new UserError('Pick a channel.'); });
  client.commands.add(new SlashCommandBuilder().setName('b').setDescription('b'), async (i) => {
    await i.deferReply();
    host.answer('community.kick', { error: { code: 'FORBIDDEN', detail: undefined, retryAfterMs: undefined } });
    await i.member.kick();
  });
  ex.onInteraction(slash('a'));
  await settle();
  assert.equal(host.last('interactions.respond').args[1].val.content, 'Pick a channel.');
  ex.onInteraction(slash('b'));
  await settle();
  assert.equal(host.last('interactions.followup').args[1].content, "I'm not allowed to do that here.");
  assert.equal(errors.length, 1);
  assert.equal(errors[0].method, 'community.kick');
});

test('showModal, then the submit reads its fields', async () => {
  const { client, ex } = readyClient();
  client.commands.add(new SlashCommandBuilder().setName('form').setDescription('Form'), (i) =>
    i.showModal(new ModalBuilder().setCustomId('f').setTitle('Form')
      .addTextInput('Name', new TextInputBuilder().setCustomId('name').setStyle(TextInputStyle.Short))));
  let name;
  client.on('interactionCreate', (i) => { if (i.isModalSubmit()) name = i.fields.getTextInputValue('name'); });
  ex.onInteraction(slash('form'));
  assert.equal(host.last('interactions.respond').args[1].tag, 'modal');
  ex.onInteraction(submit('f', [{ id: undefined, customId: 'name', componentType: 4, value: 'Ada', values: [] }]));
  assert.equal(name, 'Ada');
});

test('autocomplete returns what respond was given', () => {
  const { client, ex } = readyClient();
  client.commands.add(new SlashCommandBuilder().setName('pick').setDescription('Pick'), undefined, (i) =>
    i.respond([{ name: i.options.getFocused(), value: 'v' }]));
  const choices = ex.onAutocomplete(autocomplete('pick', [{ name: 'q', kind: 'string', value: { tag: 'text', val: 'ab' }, focused: true }]));
  assert.deepEqual(choices.map((c) => c.name), ['ab']);
});

test('followUp resolves with the message, or null for none', async () => {
  const { client, ex } = readyClient();
  const got = [];
  client.commands.add(new SlashCommandBuilder().setName('f').setDescription('f'), async (i) => {
    await i.reply('first');
    host.answer('interactions.followup', 'MSG7');
    got.push(await i.followUp('second'));
    host.answer('interactions.followup', undefined);
    got.push(await i.followUp({ content: 'third', ephemeral: true }));
  });
  ex.onInteraction(slash('f'));
  await settle();
  assert.equal(got[0].id, 'MSG7');
  assert.equal(got[1], null);
});
