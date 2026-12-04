// Ships the WIT package with the npm package, so `zbot build` and jco find it in node_modules.
import { cpSync, rmSync } from 'node:fs';

rmSync('wit', { recursive: true, force: true });
cpSync('../../wit', 'wit', { recursive: true });
