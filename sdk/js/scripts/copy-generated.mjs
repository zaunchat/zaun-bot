// Copies the WIT declarations (generated/*.d.ts) next to the compiled output, since
// tsc does not copy .d.ts files and dist/wit.d.ts references them.
import { cpSync } from 'node:fs';

cpSync('src/generated', 'dist/generated', { recursive: true });

// tsc leaves `/// <reference path>` out of declaration output: put the WIT module declarations
// back in front of the entry, so `zaun:bot/*` types resolve for anyone importing `@zaun/bot`.
import { readFileSync, writeFileSync } from 'node:fs';

const entry = 'dist/index.d.ts';
// (The SDK's own `globals.d.ts` stays private: public types never use those web APIs.)
const refs = '/// <reference path="./generated/bot-sdk.d.ts" />\n';
const text = readFileSync(entry, 'utf8');
if (!text.startsWith(refs)) writeFileSync(entry, refs + text);
