// Fails when src/generated is not what `jco guest-types` makes from ../../wit (CI runs this).
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const tmp = mkdtempSync(join(tmpdir(), 'zaun-types-'));
process.on('exit', () => rmSync(tmp, { recursive: true, force: true }));
execFileSync('npx', ['jco', 'guest-types', '../../wit', '--world-name', 'bot-sdk', '-o', tmp], { stdio: 'ignore' });

const files = (dir, base = '') => readdirSync(join(dir, base)).flatMap((f) => {
  const rel = join(base, f);
  return statSync(join(dir, rel)).isDirectory() ? files(dir, rel) : [rel];
});
const want = files(tmp).sort();
const have = files('src/generated').sort();
const stale = want.filter((f) => !have.includes(f) || readFileSync(join(tmp, f), 'utf8') !== readFileSync(join('src/generated', f), 'utf8'));
const extra = have.filter((f) => !want.includes(f));
if (stale.length || extra.length) {
  console.error('src/generated is out of date with wit/: run `npm run types`', { stale, extra });
  process.exit(1);
}
console.log(`src/generated matches wit/ (${want.length} files)`);
