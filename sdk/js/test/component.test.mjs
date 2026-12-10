// Builds examples/ts/ping (a default-exported Client) into a real component, checks its imports, then runs it (transpiled by
// jco) against the mock host: /ping must answer "pong". Slow (a ~24 MB component), so it runs
// only with ZAUN_TS_COMPONENT_TESTS=1 (CI sets it).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { host } from './mocks/host.mjs';
import { member, slash } from './fixtures.mjs';

const enabled = process.env.ZAUN_TS_COMPONENT_TESTS === '1';
const root = join(dirname(fileURLToPath(import.meta.url)), '../../..');
const example = join(root, 'examples/ts/ping');
const out = join(root, 'target/ts-component-test');
const npx = (cwd, ...args) => execFileSync('npx', ['--no', ...args], { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

// The same rule as scripts/check-imports.sh: only what a zaun-host provides.
const ALLOWED = /^(zaun:bot\/|wasi:(cli|io|clocks|random|filesystem)\/)/;

test('the TypeScript ping example builds into a component a host can run', { skip: !enabled, timeout: 600_000 }, async () => {
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, 'entry.mjs'), `import client from ${JSON.stringify(join(example, 'src/index.ts'))};\n`
    + 'export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = client.exports();\n');
  npx(example, 'esbuild', join(out, 'entry.mjs'), '--bundle', '--format=esm', '--platform=neutral', '--target=es2022',
    '--external:zaun:bot/*', `--outfile=${join(out, 'bot.js')}`, '--log-level=warning');
  npx(out, 'jco', 'componentize', 'bot.js', '--wit', join(root, 'wit'), '--world-name', 'bot',
    '--disable', 'http', '--disable', 'fetch-event', '-o', 'bot.wasm');

  const imports = [...npx(out, 'jco', 'wit', 'bot.wasm').matchAll(/^\s*import ([^;]+);/gm)].map((m) => m[1]);
  assert.ok(imports.some((i) => i.startsWith('zaun:bot/interactions')), 'imports zaun:bot/interactions');
  assert.deepEqual(imports.filter((i) => !ALLOWED.test(i)), [], 'only host-provided imports');

  npx(out, 'jco', 'transpile', 'bot.wasm', '-o', 'transpiled', '--no-typescript', '--name', 'bot');
  const bot = await import(pathToFileURL(join(out, 'transpiled/bot.js')).href);
  host.reset();
  const reg = bot.init([]);
  assert.equal(reg.commands[0].name, 'ping');
  bot.onInteraction(slash('ping'));
  const call = host.last('interactions.respond');
  assert.ok(call, 'the bot answered');
  assert.equal(call.args[1].tag, 'message');
  assert.equal(call.args[1].val.content, 'pong 🏓');
});

// The object layer inside StarlingMonkey: `export default client`, and `await` on host calls (a
// refusal caught by `try`) finishing within the export call that started them.
test('the TypeScript welcome-dm example (a default-exported Client) awaits inside one call', { skip: !enabled, timeout: 600_000 }, async () => {
  const dir = join(out, 'welcome');
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const src = join(root, 'examples/ts/welcome-dm/src/index.ts');
  writeFileSync(join(dir, 'entry.mjs'), `import client from ${JSON.stringify(src)};\n`
    + 'export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = client.exports();\n');
  npx(example, 'esbuild', join(dir, 'entry.mjs'), '--bundle', '--format=esm', '--platform=neutral', '--target=es2022',
    '--external:zaun:bot/*', `--outfile=${join(dir, 'bot.js')}`, '--log-level=warning');
  npx(dir, 'jco', 'componentize', 'bot.js', '--wit', join(root, 'wit'), '--world-name', 'bot',
    '--disable', 'http', '--disable', 'fetch-event', '-o', 'bot.wasm');
  npx(dir, 'jco', 'transpile', 'bot.wasm', '-o', 'transpiled', '--no-typescript', '--name', 'bot');
  const bot = await import(pathToFileURL(join(dir, 'transpiled/bot.js')).href);
  host.reset();
  assert.deepEqual(bot.init([]).commands.map((c) => c.name), ['dm-me', 'greeted']);
  host.answer('community.listChannels', []);
  host.answer('community.listRoles', []);
  host.answer('communitySettings.get', { error: { code: 'UNSUPPORTED', detail: undefined, retryAfterMs: undefined } });
  bot.onEvent({ tag: 'ready', val: { botId: 'B1', memberId: 'ME', communityId: 'G1' } });
  host.answer('messages.dm', ['D1', 'MSG1']);
  bot.onEvent({ tag: 'member-joined', val: { ...member, memberId: 'M5' } });
  assert.match(host.last('messages.dm').args[1].content, /^Welcome, Ada!/);
  host.answer('messages.dm', { error: { code: 'FORBIDDEN', detail: 'dms_closed', retryAfterMs: undefined } });
  bot.onInteraction(slash('dm-me'));
  assert.match(host.last('interactions.respond').args[1].val.content, /turned off/);
  bot.onInteraction(slash('greeted'));
  assert.equal(host.last('interactions.respond').args[1].val.content, 'I welcomed 1 member(s) since I started.');
});
