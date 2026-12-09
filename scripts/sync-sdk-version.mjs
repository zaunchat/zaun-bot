#!/usr/bin/env node
// Sets every pin of the TypeScript SDK's version to the one in sdk/js/package.json: the TS
// examples' `@zaun/bot` dependency and package-lock.json's records of the workspace, so that
// `npm ci` installs the workspace's own SDK. The release workflow runs it after setting the
// release's version (release-version writes only sdk/js/package.json's own "version").
//
// With --scaffold it also sets the version `zbot new --ts` writes into a new bot's package.json.
// Stable releases only: a new bot installs the SDK from npm, where a dev version never is.
//
// Usage: node scripts/sync-sdk-version.mjs [--scaffold]

import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "..");
const at = (p) => path.join(root, p);
const version = JSON.parse(fs.readFileSync(at("sdk/js/package.json"), "utf8")).version;

// npm writes JSON with two spaces and a final newline, so a parse and stringify keeps the files
// byte for byte apart from the versions.
function editJson(file, edit) {
  const before = fs.readFileSync(at(file), "utf8");
  const json = JSON.parse(before);
  edit(json);
  const after = `${JSON.stringify(json, null, 2)}\n`;
  if (after !== before) fs.writeFileSync(at(file), after);
  console.log(`${file}: @zaun/bot ${version}${after === before ? " (already)" : ""}`);
}

const examples = fs
  .readdirSync(at("examples/ts"), { withFileTypes: true })
  .filter((d) => d.isDirectory() && fs.existsSync(at(`examples/ts/${d.name}/package.json`)))
  .map((d) => `examples/ts/${d.name}`);

for (const dir of examples) {
  editJson(`${dir}/package.json`, (pkg) => {
    if (!pkg.dependencies?.["@zaun/bot"]) throw new Error(`${dir} does not depend on @zaun/bot`);
    pkg.dependencies["@zaun/bot"] = version;
  });
}

editJson("package-lock.json", (lock) => {
  lock.packages["sdk/js"].version = version;
  for (const dir of examples) lock.packages[dir].dependencies["@zaun/bot"] = version;
});

if (process.argv.includes("--scaffold")) {
  const file = "crates/zbot/src/scaffold.rs";
  const before = fs.readFileSync(at(file), "utf8");
  const pin = /("@zaun\/bot": ")[^"]+(")/;
  if (!pin.test(before)) throw new Error(`${file} has no "@zaun/bot" pin`);
  fs.writeFileSync(at(file), before.replace(pin, `$1${version}$2`));
  console.log(`${file}: @zaun/bot ${version}`);
}
