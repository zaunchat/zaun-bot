import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  Colors, DurationError, MemoryStorage, Pages, Rng, Scheduler, Store, ago, bold, channelMention, codeBlock,
  describeDuration, escapeMarkdown, fill, formatDuration, inlineCode, keyValues, makeCustomId, parseDuration,
  parseMemberId, plural, quote, splitCustomId, splitList, suggest, truncate, until, utc,
} from '../dist/index.js';

test('markdown and text, as the Rust SDK writes them', () => {
  assert.equal(escapeMarkdown('a*b_c~d`e|f<@x>[l](u) \\ @everyone'), 'a\\*b\\_c\\~d\\`e\\|f\\<\\@x>\\[l](u) \\\\ \\@everyone');
  assert.equal(escapeMarkdown('# title\n- item\n  > quote\nx - y'), '\\# title\n\\- item\n  \\> quote\nx - y');
  assert.equal(inlineCode('a`b'), '`` a`b ``');
  assert.equal(codeBlock('rust', 'fn main() {}'), '```rust\nfn main() {}\n```');
  assert.equal(codeBlock('a```b'), '```\na`​``b\n```');
  assert.equal(quote('a\nb'), '> a\n> b');
  assert.equal(bold('x'), '**x**');
  assert.equal(channelMention('C'), '<#C>');
  assert.equal(plural(1, 'vote', 'votes'), '1 vote');
  assert.equal(plural(2n, 'vote', 'votes'), '2 votes');
  assert.equal(truncate('héllo!', 5), 'héll…');
  assert.equal(fill('{member} joined {x}', { member: '<@A>' }), '<@A> joined {x}');
  assert.deepEqual(splitList('1,000 | 2,000'), ['1,000', '2,000']);
  assert.deepEqual(splitList('a, b,,c'), ['a', 'b', 'c']);
  assert.equal(keyValues({ By: 'Sam', Reason: 'spam' }), '**By:** Sam\n**Reason:** spam');
  assert.equal(parseMemberId(' <@!AAAAAAAAAAAAAAAAAAAAAQ> '), 'AAAAAAAAAAAAAAAAAAAAAQ');
  assert.equal(parseMemberId('nope'), undefined);
  assert.equal(Colors.Green, 0x2f9e44);
  assert.deepEqual(suggest('bu', [['Billing', 'b'], ['Bugs', 'x'], 'Rebuild']).map((c) => c.name), ['Bugs', 'Rebuild']);
});

test('durations', () => {
  assert.equal(parseDuration('1h30m'), 5_400_000);
  assert.equal(parseDuration(' 2 Days, 3 hours '), (2 * 86_400 + 3 * 3600) * 1000);
  assert.equal(parseDuration('90 secs'), 90_000);
  for (const [text, kind] of [['', 'empty'], ['10', 'missing-unit'], ['3y', 'unknown-unit'], ['soon', 'invalid']]) {
    assert.throws(() => parseDuration(text), (e) => e instanceof DurationError && e.kind === kind, text);
  }
  assert.throws(() => parseDuration('5w', { max: 28 * 86_400_000 }), { message: 'That is too long: at most 4 weeks.' });
  assert.throws(() => parseDuration('10'), { message: '10 what? Add a unit: 10m, 10h or 10d.' });
  for (const t of ['1h 30m', '2w 1d', '45s', '1d 1s']) assert.equal(formatDuration(parseDuration(t)), t);
  assert.equal(formatDuration(0), '0s');
  assert.equal(describeDuration(3_725_000), '1 hour 2 minutes');
  const now = 1_765_375_380_000;
  assert.equal(utc(now), '2025-12-10 14:03 UTC');
  assert.equal(ago(now - 3 * 3_600_000, now), '3 hours ago');
  assert.equal(ago(now - 30_000, now), 'just now');
  assert.equal(until(now + 90_000, now), 'in 1 minute');
});

test('Rng matches the Rust SDK for a seed and stays in range', () => {
  // The first SplitMix64 outputs for seed 0 (reference values of the algorithm).
  const r = Rng.seeded(0n);
  assert.equal(r.next(), 0xe220a8397b1dcdafn);
  assert.equal(r.next(), 0x6e789e6aa1b965f4n);
  const rng = Rng.seeded(99n);
  for (let k = 0; k < 1000; k++) {
    const n = rng.range(6, 1);
    assert.ok(n >= 1 && n <= 6);
  }
  assert.equal(rng.pick([]), undefined);
  assert.equal(new Set(rng.sample(['a', 'b', 'c'], 3)).size, 3);
  assert.ok(!rng.chance(0) && rng.chance(1));
});

test('custom ids', () => {
  const id = makeCustomId('vote', 'P1', 3);
  assert.equal(id, 'vote:P1:3');
  assert.deepEqual(splitCustomId(id), { name: 'vote', args: ['P1', '3'], rest: 'P1:3' });
  assert.deepEqual(splitCustomId('open'), { name: 'open', args: [], rest: '' });
  assert.equal(makeCustomId('note', 'a', 'b:c'), 'note:a:b:c');
  assert.throws(() => makeCustomId('x', 'a:b', 'c'));
  assert.throws(() => makeCustomId('x', 'y'.repeat(100)));
});

test('pages', () => {
  const lines = Array.from({ length: 25 }, (_, n) => `line ${n + 1}`);
  const pages = Pages.of(lines, 10);
  assert.equal(pages.length, 3);
  assert.equal(pages.page(9), pages.page(2));
  const row = pages.reply('page', 'k', 0).components[0].toWit();
  assert.deepEqual(row.components.map((c) => [c.val.customId, c.val.disabled]), [['page:k:0', true], ['page:k:0:at', true], ['page:k:1', false]]);
  assert.equal(Pages.of(['one'], 10).reply('page', 'k', 0).components.length, 0);
  assert.deepEqual(Pages.byLength(['aaaa', 'bbbb', 'cccc', 'dddddddddd'], 9).pages, ['aaaa\nbbbb', 'cccc', 'dddddddd…']);
});

test('Store: namespaces, JSON, counters, pages of keys', () => {
  const mem = new MemoryStorage();
  const polls = new Store('polls', mem);
  polls.set('p1', { yes: [] });
  polls.update('p1', (p) => p.yes.push('A'), { yes: [] });
  assert.deepEqual(polls.get('p1'), { yes: ['A'] });
  assert.equal(polls.incr('made'), 1);
  assert.equal(polls.incr('made', 2), 3);
  polls.scope('votes').set('x', 1);
  assert.deepEqual([...mem.map.keys()].sort(), ['polls:made', 'polls:p1', 'polls:votes:x']);
  assert.deepEqual(polls.keys(), ['made', 'p1', 'votes:x']);
  mem.setString('polls:broken', '{');
  assert.equal(polls.get('broken', 'fallback'), 'fallback');
  const many = new Store('n', mem);
  for (let k = 0; k < 2500; k++) many.set(String(k).padStart(5, '0'), k);
  assert.equal(many.keys().length, 2500);
  assert.equal(polls.clear(), 4);
});

test('Scheduler: one-shot and repeating timers survive a restart', () => {
  const mem = new MemoryStorage();
  const calls = [];
  const fake = {
    after: (ms, tag) => calls.push(`after ${ms} ${tag}`),
    every: (ms, tag) => calls.push(`every ${ms} ${tag}`),
    cancel: (id) => calls.push(`cancel ${id}`),
  };
  let now = 1_000_000;
  const s = new Scheduler(mem, fake, () => now);
  s.schedule('r:1', 600_000, { text: 'stretch' });
  s.schedule('r:1', 60_000, { text: 'stand up' });
  s.repeat('daily', 86_400_000);
  assert.deepEqual(calls, ['after 600000 ~timers:r:1', 'cancel 1', 'after 60000 ~timers:r:1', 'every 86400000 ~timers:daily']);
  assert.equal(s.fired({ id: 1, tag: '~timers:r:1' }), undefined, 'replaced');
  now += 30_000;
  const calls2 = [];
  const after = new Scheduler(mem, { ...fake, after: (ms, tag) => calls2.push(`after ${ms} ${tag}`), every: (ms, tag) => calls2.push(`every ${ms} ${tag}`) }, () => now);
  assert.equal(after.restore(), 2);
  assert.deepEqual([...calls2].sort(), ['after 30000 ~timers:r:1', 'every 86400000 ~timers:daily']);
  const r1 = calls2.indexOf('after 30000 ~timers:r:1') + 1;
  assert.deepEqual(after.fired({ id: r1, tag: '~timers:r:1' }), { name: 'r:1', payload: { text: 'stand up' }, repeating: false });
  assert.equal(after.fired({ id: r1, tag: '~timers:r:1' }), undefined, 'fires once');
  after.cancel('daily');
  assert.equal(mem.map.size, 0);
});
