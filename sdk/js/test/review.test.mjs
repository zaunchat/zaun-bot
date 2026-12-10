import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { Client, PermissionFlagsBits, Verdict, authorHas } from '../dist/index.js';
import { host } from './mocks/host.mjs';

beforeEach(() => host.reset());

function item(content, permissions = 0n, kind = 'post', stickerIds = []) {
  return {
    kind, channelId: 'C1', messageId: 'M1', authorId: 'U1', authorRoleIds: [],
    authorPermissions: permissions, content, embeds: [], attachments: [], stickerIds,
    mentions: { everyone: false, members: [], roles: [] },
    previousContent: kind === 'edit' ? 'before' : undefined,
  };
}

test('without a handler every post is allowed', () => {
  const bot = new Client();
  assert.deepEqual(bot.exports().onReview(item('anything')), { tag: 'allow' });
});

test('a handler blocks, flags and skips whom it chooses', () => {
  const bot = new Client().onReview((i) => {
    if (authorHas(i, PermissionFlagsBits.ManageMessages)) return Verdict.allow();
    if (i.content.includes('badword')) return Verdict.block('no bad words');
    if (i.kind === 'edit') return Verdict.flag(`edited from ${i.previousContent}`);
    return Verdict.allow();
  });
  const ex = bot.exports();
  assert.deepEqual(ex.onReview(item('a badword')), { tag: 'block', val: 'no bad words' });
  assert.deepEqual(ex.onReview(item('a badword', PermissionFlagsBits.ManageMessages)), { tag: 'allow' });
  assert.deepEqual(ex.onReview(item('new', 0n, 'edit')), { tag: 'flag', val: 'edited from before' });
});

test('a handler that throws or answers later gives no verdict', () => {
  const ex = new Client().onReview(() => { throw new Error('boom'); }).exports();
  assert.throws(() => ex.onReview(item('x')), /boom/);
  const later = new Client().onReview(async () => Verdict.allow()).exports();
  assert.throws(() => later.onReview(item('x')), /synchronously/);
});

test('a handler sees the stickers a post carries', () => {
  const bot = new Client().onReview((i) =>
    i.stickerIds.includes('S-BANNED') ? Verdict.block('that sticker is not allowed') : Verdict.allow());
  const ex = bot.exports();
  assert.deepEqual(ex.onReview(item('', 0n, 'post', ['S-OK'])), { tag: 'allow' });
  assert.deepEqual(ex.onReview(item('', 0n, 'post', ['S-OK', 'S-BANNED'])), {
    tag: 'block', val: 'that sticker is not allowed',
  });
});
