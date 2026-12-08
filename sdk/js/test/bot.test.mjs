import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Bot, ModalBuilder, SlashCommandBuilder, TextInputBuilder, ZaunError } from '../dist/index.js';
import { host } from './mocks/host.mjs';
import { autocomplete, click, slash, submit } from './fixtures.mjs';

beforeEach(() => host.reset());

function pingBot() {
  const bot = new Bot();
  bot.command(new SlashCommandBuilder().setName('ping').setDescription('Ping'), (i) => {
    i.reply('pong');
  });
  return bot;
}

test('init registers the commands and emits init', () => {
  const bot = pingBot();
  let started = false;
  bot.on('init', () => { started = true; });
  const reg = bot.exports().init([['greeting', 'hi']]);
  assert.equal(reg.commands[0].name, 'ping');
  assert.equal(bot.config.get('greeting'), 'hi');
  assert.ok(started);
});

test('/ping replies through interactions.respond', () => {
  const bot = pingBot();
  bot.exports().onInteraction(slash('ping'));
  const call = host.last('interactions.respond');
  assert.equal(call.args[0], 'I1');
  assert.equal(call.args[1].tag, 'message');
  assert.equal(call.args[1].val.content, 'pong');
});

test('options resolve by type', () => {
  const bot = new Bot();
  let seen;
  bot.command(new SlashCommandBuilder().setName('echo').setDescription('Echo'), (i) => {
    seen = { text: i.options.getString('text', true), n: i.options.getInteger('n'), missing: i.options.getBoolean('flag') };
  });
  bot.exports().onInteraction(slash('echo', [
    { name: 'text', kind: 'string', value: { tag: 'text', val: 'hey' }, focused: false },
    { name: 'n', kind: 'integer', value: { tag: 'integer', val: 7n }, focused: false },
  ]));
  assert.deepEqual(seen, { text: 'hey', n: 7, missing: null });
});

test('autocomplete returns the choices', () => {
  const bot = new Bot();
  bot.command({
    data: new SlashCommandBuilder().setName('find').setDescription('Find').addStringOption((o) => o.setName('q').setDescription('q').setAutocomplete()),
    autocomplete: (i) => i.respond([{ name: `${i.options.getFocused()}!`, value: 'v' }]),
  });
  const out = bot.exports().onAutocomplete(autocomplete('find', [{ name: 'q', kind: 'string', value: { tag: 'text', val: 'ab' }, focused: true }]));
  assert.deepEqual(out, [{ name: 'ab!', nameLocalizations: [], value: { tag: 'text', val: 'v' } }]);
});

test('components route by custom id prefix and update the message', () => {
  const bot = new Bot();
  bot.component('vote:', (i) => i.update(`voted ${i.customId.slice(5)}`));
  bot.exports().onInteraction(click('vote:yes'));
  const call = host.last('interactions.respond');
  assert.equal(call.args[1].tag, 'update-message');
  assert.equal(call.args[1].val.content, 'voted yes');
});

test('modals: show, then read the submitted fields', () => {
  const bot = new Bot();
  bot.command(new SlashCommandBuilder().setName('fb').setDescription('Feedback'), (i) => i.showModal(
    new ModalBuilder().setCustomId('fb').setTitle('Feedback').addTextInput('Body', new TextInputBuilder().setCustomId('body')),
  ));
  bot.modal('fb', (i) => i.reply({ content: `got ${i.fields.getTextInputValue('body')}`, ephemeral: true }));
  const ex = bot.exports();
  ex.onInteraction(slash('fb'));
  assert.equal(host.last('interactions.respond').args[1].tag, 'modal');
  ex.onInteraction(submit('fb', [{ id: undefined, customId: 'body', componentType: 4, value: 'nice', values: [] }]));
  const reply = host.last('interactions.respond').args[1];
  assert.equal(reply.val.content, 'got nice');
  assert.equal(reply.val.flags.ephemeral, true);
});

test('a handler that throws is logged and answered privately', () => {
  const bot = new Bot();
  const errors = [];
  bot.on('error', (e) => { errors.push(e.message); });
  bot.command(new SlashCommandBuilder().setName('boom').setDescription('Fails'), () => { throw new Error('bad'); });
  bot.exports().onInteraction(slash('boom'));
  assert.deepEqual(errors, ['bad']);
  assert.ok(host.last('log.write').args[1].includes('bad'));
  assert.equal(host.last('interactions.respond').args[1].val.flags.ephemeral, true);
});

test('host refusals become ZaunError', () => {
  host.answer('messages.send', { error: { code: 'FORBIDDEN', detail: 'missing', retryAfterMs: undefined } });
  const bot = new Bot();
  assert.throws(() => bot.messages.send('C1', 'hi'), (e) => e instanceof ZaunError && e.code === 'FORBIDDEN');
});

test('events map to discord.js-style names', () => {
  const bot = new Bot();
  const seen = [];
  bot.on('memberAdd', (m) => seen.push(`join ${m.displayName}`));
  bot.on('messageDelete', (m) => seen.push(`del ${m.messageId}`));
  const ex = bot.exports();
  ex.onEvent({ tag: 'member-joined', val: { memberId: 'M2', displayName: 'Bo', roleIds: [], joinedAt: 1n, botId: undefined, voiceChannel: undefined, statusText: undefined, statusEmoji: undefined } });
  ex.onEvent({ tag: 'message-deleted', val: { channelId: 'C1', messageId: 'G1' } });
  assert.deepEqual(seen, ['join Bo', 'del G1']);
});

test('storage JSON and timers', () => {
  const store = new Map();
  host.answer('storage.set', (k, v) => { store.set(k, v); });
  host.answer('storage.get', (k) => store.get(k));
  host.answer('timers.after', () => 3n);
  const bot = new Bot();
  bot.storage.setJSON('votes', { yes: 2 });
  assert.deepEqual(bot.storage.getJSON('votes'), { yes: 2 });
  assert.equal(bot.timers.after(1000, 'tick'), 3);
  let fired;
  bot.on('timer', (t) => { fired = t; });
  bot.exports().onTimer(3n, 'tick');
  assert.deepEqual(fired, { id: 3, tag: 'tick' });
});
