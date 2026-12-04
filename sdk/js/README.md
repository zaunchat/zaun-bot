# @zaun/bot (planned)

The TypeScript SDK is a **tier-1 target, planned for milestone B5**. It will offer the same
builders and `Bot` handlers as the Rust SDK (`crates/zaun-bot`).

Until then you can write a bot in plain JavaScript against the generated bindings:

```sh
npm install
npm run types                      # TypeScript declarations for the zaun:bot world → ./types
zbot new mybot --lang ts           # a starting point (zbot is the Rust CLI in crates/zbot)
```

Build with jco. `zbot build` does this for you; the two `--disable` flags are required, because
a Zaun host gives bots no `wasi:http` (network goes through `zaun:bot/http`):

```sh
npx jco componentize bot.js --wit wit --world-name bot \
  --disable http --disable fetch-event -o bot.wasm
```

Expect components of about 11 MB (the JavaScript engine is inside) that take about 10 s to
compile the first time a host loads them; hosts cache the compiled code.
