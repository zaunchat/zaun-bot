// Builds examples/ts/ping into a real component, checks its imports, then runs it (transpiled by
// jco) against the mock host: /ping must answer "pong". Slow (a ~24 MB component), so it runs
// only with ZAUN_TS_COMPONENT_TESTS=1 (CI sets it).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { host } from './mocks/host.mjs';
import { slash } from './fixtures.mjs';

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
  npx(example, 'esbuild', 'src/index.ts', '--bundle', '--format=esm', '--platform=neutral', '--target=es2022',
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
