// `client.commands` (with sub-commands and guards), `client.components` and `client.modals`.
import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import {
  Client, ModalBuilder, PermissionFlagsBits as F, SlashCommandBuilder, TextInputBuilder, UserError, ZaunError,
} from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { autocomplete, click, member, slash, submit } from './fixtures.mjs';
import { settle } from './client-fixtures.mjs';

beforeEach(() => host.reset());

const def = new SlashCommandBuilder().setName('tickets').setDescription('Tickets');
const sub = (name, group, subCommand, options = []) => slash(name, options, { group, subCommand });
const answers = () => host.calls.filter((c) => c.fn === 'interactions.respond').map((c) => c.args[1].val.content);

test('init registers the commands and sets the configuration', () => {
  const client = new Client();
  client.commands.add(new SlashCommandBuilder().setName('ping').setDescription('Ping'), (i) => i.reply('pong'));
  let started = false;
  client.on('init', () => { started = true; });
  const reg = client.exports().init([['greeting', 'hi']]);
  assert.equal(reg.commands[0].name, 'ping');
  assert.equal(client.config.get('greeting'), 'hi');
  assert.ok(started);
});

test('options resolve by type', () => {
  const client = new Client();
  let seen;
  client.commands.add(new SlashCommandBuilder().setName('echo').setDescription('Echo'), (i) => {
    seen = { text: i.options.getString('text', true), n: i.options.getInteger('n'), missing: i.options.getBoolean('flag') };
  });
  client.exports().onInteraction(slash('echo', [
    { name: 'text', kind: 'string', value: { tag: 'text', val: 'hey' }, focused: false },
    { name: 'n', kind: 'integer', value: { tag: 'integer', val: 7n }, focused: false },
  ]));
  assert.deepEqual(seen, { text: 'hey', n: 7, missing: null });
});

test('autocomplete as the third argument, or in the options', () => {
  const client = new Client();
  const q = new SlashCommandBuilder().setName('find').setDescription('Find').addStringOption((o) => o.setName('q').setDescription('q').setAutocomplete());
  client.commands.add(q, undefined, (i) => i.respond([{ name: `${i.options.getFocused()}!`, value: 'v' }]));
  const typed = [{ name: 'q', kind: 'string', value: { tag: 'text', val: 'ab' }, focused: true }];
  assert.deepEqual(client.exports().onAutocomplete(autocomplete('find', typed)), [{ name: 'ab!', nameLocalizations: [], value: { tag: 'text', val: 'v' } }]);
  client.commands.add(q, undefined, { autocomplete: (i) => i.respond([{ name: 'x', value: 'y' }]) });
  assert.equal(client.exports().onAutocomplete(autocomplete('find', typed))[0].name, 'x');
});

test('sub-commands route by the longest path; the command catches the rest', () => {
  const seen = [];
  const client = new Client();
  client.commands
    .add(def, (i) => seen.push(`tickets ${i.options.getSubcommand(false)}`))
    .subcommand('tickets settings set', () => seen.push('set'))
    .subcommand('tickets close', () => seen.push('close'));
  const on = client.exports().onInteraction;
  on(sub('tickets', 'settings', 'set'));
  on(sub('tickets', undefined, 'close'));
  on(sub('tickets', undefined, 'open'));
  on(sub('other', undefined, undefined));
  assert.deepEqual(seen, ['set', 'close', 'tickets open']);
});

test('components route by custom id prefix; modals by custom id', async () => {
  const client = new Client();
  client.components.add('vote:', (i) => i.update(`voted ${i.customId.slice(5)}`));
  client.commands.add(new SlashCommandBuilder().setName('fb').setDescription('Feedback'), (i) => i.showModal(
    new ModalBuilder().setCustomId('fb').setTitle('Feedback').addTextInput('Body', new TextInputBuilder().setCustomId('body')),
  ));
  client.modals.add('fb', (i) => i.reply({ content: `got ${i.fields.getTextInputValue('body')}`, ephemeral: true }));
  const ex = client.exports();
  ex.onInteraction(click('vote:yes'));
  await settle();
  const vote = host.last('interactions.respond').args[1];
  assert.equal(vote.tag, 'update-message');
  assert.equal(vote.val.content, 'voted yes');
  ex.onInteraction(slash('fb'));
  await settle();
  assert.equal(host.last('interactions.respond').args[1].tag, 'modal');
  ex.onInteraction(submit('fb', [{ id: undefined, customId: 'body', componentType: 4, value: 'nice', values: [] }]));
  await settle();
  const reply = host.last('interactions.respond').args[1];
  assert.equal(reply.val.content, 'got nice');
  assert.equal(reply.val.flags.ephemeral, true);
});

test('thrown errors answer the invoker ephemerally in plain words', async () => {
  const client = new Client();
  client.commands
    .add(new SlashCommandBuilder().setName('a').setDescription('a'), () => { throw new UserError('Pick a text channel.'); })
    .add(new SlashCommandBuilder().setName('b').setDescription('b'), () => { throw new ZaunError('FORBIDDEN'); })
    .add(new SlashCommandBuilder().setName('c').setDescription('c'), async (i) => { await i.deferReply(); throw new Error('bug'); });
  let errors = 0;
  client.on('error', () => { errors += 1; });
  const on = client.exports().onInteraction;
  on(slash('a'));
  on(slash('b'));
  on(slash('c'));
  await settle();
  const replies = host.calls.filter((c) => c.fn === 'interactions.respond' && c.args[1].tag === 'message').map((c) => c.args[1].val);
  assert.deepEqual(replies.map((v) => [v.content, v.flags.ephemeral]), [['Pick a text channel.', true], ["I'm not allowed to do that here.", true]]);
  assert.equal(host.last('interactions.followup').args[1].content, 'Something went wrong.', 'a deferred reply gets a follow-up');
  assert.equal(errors, 2, 'a UserError is no bug');
});

test('guards: roles, the bot\'s permissions, cooldowns, checks', async () => {
  const ran = [];
  const client = new Client();
  client.commands
    .add(new SlashCommandBuilder().setName('ban').setDescription('Ban'), () => ran.push('ban'), { roles: ['mods'], botNeeds: F.BanMembers })
    .add({ data: new SlashCommandBuilder().setName('roll').setDescription('Roll'), execute: () => ran.push('roll'), cooldown: 10_000 });
  client.components.add('vote:', () => ran.push('vote'), { check: (i) => (i.member.roles.has('voters') ? undefined : 'Only voters vote.') });
  client.now = () => 1_000_000;
  const on = client.exports().onInteraction;
  const as = (raw, roleIds, appPermissions = 0n) => ({ ...raw, member: { ...member, roleIds }, appPermissions });
  on(as(slash('ban'), [], F.BanMembers));
  on(as(slash('ban'), ['mods']));
  on(as(slash('ban'), ['mods'], F.BanMembers));
  on(slash('roll'));
  on(slash('roll'));
  on(as(click('vote:P1:yes'), []));
  on(as(click('vote:P1:yes'), ['voters']));
  await settle();
  assert.deepEqual(ran, ['ban', 'roll', 'vote']);
  assert.deepEqual(answers(), [
    'You need one of these roles: <@&mods>.',
    'I need Ban Members in this channel.',
    'Slow down: try again in 10 seconds.',
    'Only voters vote.',
  ]);
});

test('a sub-command\'s guards are its own', async () => {
  const ran = [];
  const client = new Client();
  client.commands.add(def, () => ran.push('rest')).subcommand('tickets close', () => ran.push('close'), { roles: ['mods'] });
  const on = client.exports().onInteraction;
  on(sub('tickets', undefined, 'close'));
  on(sub('tickets', undefined, 'open'));
  await settle();
  assert.deepEqual(ran, ['rest']);
  assert.deepEqual(answers(), ['You need one of these roles: <@&mods>.']);
});

test('storage JSON and timers', () => {
  const store = new Map();
  host.answer('storage.set', (k, v) => { store.set(k, v); });
  host.answer('storage.get', (k) => store.get(k));
  host.answer('timers.after', () => 3n);
  const client = new Client();
  client.storage.setJSON('votes', { yes: 2 });
  assert.deepEqual(client.storage.getJSON('votes'), { yes: 2 });
  assert.equal(client.timers.after(1000, 'tick'), 3);
  let fired;
  client.on('timer', (t) => { fired = t; });
  client.exports().onTimer(3n, 'tick');
  assert.deepEqual(fired, { id: 3, tag: 'tick' });
});
