import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, PermissionFlagsBits as F, SlashCommandBuilder, UserError, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { click, member, slash } from './fixtures.mjs';

beforeEach(() => host.reset());

const def = new SlashCommandBuilder().setName('tickets').setDescription('Tickets');
const sub = (name, group, subCommand, options = []) => slash(name, options, { group, subCommand });
const answers = () => host.calls.filter((c) => c.fn === 'interactions.respond').map((c) => c.args[1].val.content);

test('sub-commands route by the longest path; the command catches the rest', () => {
  const seen = [];
  const bot = new Bot()
    .command(def, (i) => seen.push(`tickets ${i.options.getSubcommand(false)}`))
    .subcommand('tickets settings set', () => seen.push('set'))
    .subcommand('tickets close', () => seen.push('close'));
  const on = bot.exports().onInteraction;
  on(sub('tickets', 'settings', 'set'));
  on(sub('tickets', undefined, 'close'));
  on(sub('tickets', undefined, 'open'));
  on(sub('other', undefined, undefined));
  assert.deepEqual(seen, ['set', 'close', 'tickets open']);
});

test('thrown errors answer the invoker ephemerally in plain words', () => {
  const bot = new Bot()
    .command(new SlashCommandBuilder().setName('a').setDescription('a'), () => { throw new UserError('Pick a text channel.'); })
    .command(new SlashCommandBuilder().setName('b').setDescription('b'), () => { throw new ZaunError('FORBIDDEN'); })
    .command(new SlashCommandBuilder().setName('c').setDescription('c'), (i) => { i.deferReply(); throw new Error('bug'); });
  let errors = 0;
  bot.on('error', () => { errors += 1; });
  const on = bot.exports().onInteraction;
  on(slash('a'));
  on(slash('b'));
  on(slash('c'));
  const replies = host.calls.filter((c) => c.fn === 'interactions.respond' && c.args[1].tag === 'message').map((c) => c.args[1].val);
  assert.deepEqual(replies.map((v) => [v.content, v.flags.ephemeral]), [['Pick a text channel.', true], ["I'm not allowed to do that here.", true]]);
  assert.equal(host.last('interactions.followup').args[1].content, 'Something went wrong.', 'a deferred reply gets a follow-up');
  assert.equal(errors, 2, 'a UserError is no bug');
});

test('guards: roles, the bot\'s permissions, cooldowns', () => {
  const ran = [];
  const bot = new Bot()
    .command(new SlashCommandBuilder().setName('ban').setDescription('Ban'), () => ran.push('ban'))
    .roles(['mods'])
    .botNeeds(F.BanMembers)
    .command(new SlashCommandBuilder().setName('roll').setDescription('Roll'), () => ran.push('roll'))
    .cooldown(10_000)
    .component('vote:', () => ran.push('vote'))
    .check((i) => (i.member.roles.has('voters') ? undefined : 'Only voters vote.'));
  bot.now = () => 1_000_000;
  const on = bot.exports().onInteraction;
  const as = (raw, roleIds, appPermissions = 0n) => ({ ...raw, member: { ...member, roleIds }, appPermissions });
  on(as(slash('ban'), [], F.BanMembers));
  on(as(slash('ban'), ['mods']));
  on(as(slash('ban'), ['mods'], F.BanMembers));
  on(slash('roll'));
  on(slash('roll'));
  on(as(click('vote:P1:yes'), []));
  on(as(click('vote:P1:yes'), ['voters']));
  assert.deepEqual(ran, ['ban', 'roll', 'vote']);
  assert.deepEqual(answers(), [
    'You need one of these roles: <@&mods>.',
    'I need Ban Members in this channel.',
    'Slow down: try again in 10 seconds.',
    'Only voters vote.',
  ]);
});
