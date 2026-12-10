# zbot reference

`zbot` builds, packs, signs and checks bots, and prepares registry submissions. The
[publishing guide](publishing.md) shows how the commands fit together.

| Command | What it does |
|---|---|
| [`zbot new`](#zbot-new) | create a bot project |
| [`zbot build`](#zbot-build) | compile it to a WebAssembly component |
| [`zbot check`](#zbot-check) | check the manifest with the host's rules |
| [`zbot pack`](#zbot-pack) | pack and sign a `.zbot` package |
| [`zbot inspect`](#zbot-inspect) | show what a package asks for, in plain words |
| [`zbot keygen`](#zbot-keygen) | make a publisher key |
| [`zbot sign`](#zbot-sign) | sign an existing package |
| [`zbot verify`](#zbot-verify) | run every check a registry runs on a package |
| [`zbot release`](#zbot-release) | pack, sign and verify a release into `dist/` |
| [`zbot submit`](#zbot-submit) | add a release to your copy of a registry, and check it |

## Common rules

**Exit codes.** `0` when everything passed, `1` when a check refused something, `2` for a
usage or file error.

**Findings** print on standard error, each with a hint that says what to do:

```
error[E-KEY-FILE]: no publisher key was found
  hint: Run `zbot keygen` once, pass --key, or set ZBOT_SIGNING_KEY to the key file's contents.
```

They are coloured only on a terminal, and never when `NO_COLOR` is set.

**JSON.** `keygen`, `sign`, `pack`, `verify`, `check`, `release` and `submit` take
`--format json`. They then print one JSON object on standard output, with `ok` and a
`diagnostics` list of `{code, severity, message, hint, file}`.

**The signing key** is found in this order:

1. `--key PATH`;
2. the `ZBOT_SIGNING_KEY` environment variable, holding the whole key file;
3. the default path: `$XDG_CONFIG_HOME/zbot/publisher.key`, or
   `~/.config/zbot/publisher.key`.

`zbot` refuses a key file that group or others can read, a damaged file, and a registry key.
It never prints the key or the value of `ZBOT_SIGNING_KEY`. There is no option to pass the
key itself on the command line.

## `zbot new`

```sh
zbot new <name> [--lang rust|ts] [--app-id APP_ID]
```

Creates the directory `<name>` with a starter bot that answers `/ping`, its
`zaun-bot.toml` [manifest](manifest.md) and a `.gitignore`. Rust is the default; the Rust
project is its own Cargo workspace, so it also builds inside another one. Without
`--app-id`, the app id is the placeholder `com.example.<name>`, which no registry accepts:
pass `--app-id io.github.<your login>.<name>`, or change it before you release. The
TypeScript template needs `@zaun/bot` from npm, which is not published yet.

## `zbot build`

```sh
zbot build [DIR]
```

Compiles the bot in `DIR` (default: the current directory) to a WebAssembly component, and
prints where it wrote it. Rust bots build for `wasm32-wasip2`. TypeScript and JavaScript
bots build with esbuild and jco from the project's `node_modules`.

## `zbot check`

```sh
zbot check [DIR | zaun-bot.toml | FILE.zbot] [--format json]
```

Checks a manifest with the host's own rules, and checks that hosts can run its world. It
takes a project directory, a `zaun-bot.toml`, or a package.

```
Weather 0.1.0 (io.github.alice.weather)
  manifest passes the host's rules; world zaun:bot/bot@0.2.0 is supported
```

On a project directory or `zaun-bot.toml` it checks the world this zbot builds for; on a
package, the header's world (the minimum, see `zbot pack`).

Rules that only registries apply show as warnings, such as spaces around the name or
invisible characters in the description. A registry refuses a manifest that breaks them.

## `zbot pack`

```sh
zbot pack [DIR] [--component FILE] [-o OUT] [--key PATH | --unsigned] [--format json]
```

Packs the component and the manifest into a `.zbot` file, and signs it.

| Option | Meaning |
|---|---|
| `DIR` | the project holding `zaun-bot.toml` (default: `.`) |
| `--component FILE` | the component (default: what `zbot build` wrote) |
| `-o OUT` | the output file (default: `<app_id>-<version>.zbot`) |
| `--key PATH` | the publisher key (see "The signing key") |
| `--unsigned` | write an unsigned development package |

Without a key and without `--unsigned`, it refuses with `E-KEY-FILE`. An unsigned package
loads only on a host with `allow_unsigned = true`, and every registry refuses it.

`pack` uses `SOURCE_DATE_EPOCH` for the package's time when it is set.

**The world in the header.** For a 0.x component, the world it was built for. For a 1.x
component, its **minimum**: the oldest 1.x world that has every `zaun:bot` interface and
function it imports, read from the component's import types against the `@since` gates of the
WIT this zbot was built with (at least 1.0.0, never above the build). A bot built for 1.1.0
that uses only 1.0 functions gets `zaun:bot/bot@1.0.0` and installs on hosts that run 1.0.
Anything this zbot does not know (a newer interface or function) keeps the build version.
TypeScript components import the whole world, so theirs is the SDK's world. `zbot release`
writes the same header. See [host requirements](host-requirements.md#13-zaunbot-110).

## `zbot inspect`

```sh
zbot inspect FILE.zbot
```

Shows the bot's name, version, world, size and signature, and what it can do if the owner
grants everything it asks for. When the header's world (the minimum) is older than the world
the component was built for, it says both:

```
  world      zaun:bot/bot@1.0.0 (minimum host world; built for zaun:bot/bot@1.1.0)
```


```
If granted everything it asks for, this bot can:
  - answer its own slash commands, buttons and forms
  - see channels and their live messages (VIEW_CHANNEL)
  - post messages (SEND_MESSAGES)
  - no internet access
```

## `zbot keygen`

```sh
zbot keygen [-o PATH] [--format json]
```

Makes a publisher key: the secret key file (mode 0600) and `<PATH>.pub`. The default path is
`$XDG_CONFIG_HOME/zbot/publisher.key`, or `~/.config/zbot/publisher.key`. It creates the
directory with mode 0700.

It prints the key id, both paths and a reminder to back the key up. It never replaces a
file: if either file exists, it says you already have a key, writes nothing and exits 2 (as
`zreg keygen` does). It warns when the path is inside a Git working tree and Git does not
ignore it.

The key id is what a registry's publisher file lists under `[[keys]]`.

## `zbot sign`

```sh
zbot sign FILE.zbot [--key PATH] [-o OUT] [--format json]
```

Signs an existing package, unsigned or signed by another key. Without `-o`, it replaces
the input file. The package keeps its own creation time. It prints the new `sha3` and
`header_hash`.

## `zbot verify`

```sh
zbot verify FILE.zbot [--format json]
```

Runs every check a registry runs on the file itself: the signature, the world, the host's
manifest rules, the registry's text rules, and the component.

```
Weather 0.1.0 (io.github.alice.weather)
  signature   valid, by publisher key ls6RecUCe49Yw6Jh5lLT2WE3vDNc2qKXmdKU98zRX78
  world       zaun:bot/bot@0.2.0 (hosts run it)
  manifest    passes the host's rules and the registry's text rules
  component   a valid WebAssembly component, 291 KiB
  sha3        76c1a00f713b6397e9cda6dc434666916263ddc9051ceb0cab84a09121517aa6
  header_hash e9fc40484cbe250f3c87f85515d7e9480ec519e6a1c7d82cce926ea52a95c0e4
  size        298266 bytes
The file passes every check a registry runs on a package. Registry CI also checks the release row, your publisher file and the download.
```

An unsigned package fails with `E-UNSIGNED`.

## `zbot release`

```sh
zbot release [DIR] --source-repo OWNER/NAME --source-rev SHA [--repo-id ID] \
  [--component FILE] [--key PATH] [--channel stable|prerelease] [-o DIR] [--format json]
```

Packs, signs and verifies one version for a registry.

| Option | Meaning |
|---|---|
| `DIR` | the project holding `zaun-bot.toml` (default: `.`) |
| `--source-repo` | the GitHub repository the bot is built from |
| `--source-rev` | the full commit id it is built from |
| `--repo-id` | the repository's numeric GitHub id: `gh api repos/OWNER/NAME --jq .id` |
| `--component` | the component (default: what `zbot build` wrote) |
| `--key` | the publisher key (see "The signing key") |
| `--channel` | the channel you expect; the version decides it, so a mismatch is `E-CHANNEL` |
| `-o` | the output directory (default: `dist`) |

It writes:

- `<out>/<app_id>-<version>.zbot`, the signed package;
- `<out>/<app_id>-<version>.release.toml`, the source repository, commit and repository id,
  for `zbot submit`.

It prints the `releases.toml` row the registry will hold, and the `zbot submit` command to run
next. The row's `url` assumes the tag `v<version>`; `zbot submit --url` sets the real one.

It refuses to replace a package that already exists in the output directory. Without
`--repo-id` it still works, and reminds you to pass `--repo-id` to `zbot submit`.

In JSON mode it prints `file`, `sha3`, `header_hash`, `size`, `key` and `row`.

## `zbot submit`

```sh
zbot submit --registry DIR --package FILE --url HTTPS_URL --publisher HANDLE \
  [--github-login LOGIN --github-id ID] [--official FILE] [--official-key KEY] \
  [--source-repo OWNER/NAME] [--source-rev SHA] [--repo-id ID] [--format json]
```

Adds a release to your local copy (fork) of a registry, then runs the registry's whole-tree
check. It does not run the README rules yet (hidden text-direction characters, and links to
an IP address, a port or a user name); `zreg validate` and the registry's CI do. The pull
request check in the registry's CI does more: it also checks who opened the change and
downloads the package.

| Option | Meaning |
|---|---|
| `--registry` | your checkout of the registry |
| `--package` | the signed package from `zbot release` |
| `--url` | where you uploaded it: a release download of the source repository |
| `--publisher` | your handle, the name of `publishers/<handle>.toml` |
| `--github-login`, `--github-id` | for a new publisher: your login and numeric account id (`gh api users/LOGIN --jq .id`) |
| `--official` | for a community registry: a downloaded official `catalog.json` (with `catalog.json.sig` next to it). Default: `catalog.json` in the checkout or the directory above it |
| `--official-key` | optional: confirms the official key (base64url or a `.pub` file). The key used is always `policy.official.key` from `registry.toml` |
| `--source-repo`, `--source-rev`, `--repo-id` | override the release record, or replace it when it is missing |

What it writes:

- the new row at the end of `bots/<app_id>/releases.toml`;
- for a new bot, a starter `listing.toml` and `README.md`;
- for a new publisher, `publishers/<handle>.toml`, with you as maintainer, your key and a
  namespace claim: `io.github.<login>`, or the app id's domain namespace.

Starter lines are marked `TODO(zbot)`. While any mark is left, `submit` exits 1. Fill them in,
delete the marks, and run the same command again. Running it again with the same file
changes nothing. The same version with another file is refused (`E-VERSION-ORDER`).

Some problems stop it before it writes anything, and leave the registry unchanged: a
package not signed by an active key of the publisher (`E-KEY-UNKNOWN`), a GitHub source with
no repository id (`E-SOURCE-REPO`), or a new publisher without `--github-login` and
`--github-id`. Findings in the starter files, such as `TODO(zbot)` marks, come after the files
are written.

A community registry needs the official catalog to check app ids. When none is found,
`submit` reports `E-FETCH`, says which files to download, and writes nothing.

When every check passes, it ends with the Git commands for the next step. While the
publisher has no other release, that starts with a pull request holding only the publisher
file; the bot follows after it merges. When a check refuses, it prints no Git steps. See the
[publishing guide](publishing.md).

It warns when the app id is under an example domain, and when a new publisher's login does
not own the app id's namespace.

## Environment variables

| Variable | Meaning |
|---|---|
| `ZBOT_SIGNING_KEY` | the whole text of a publisher key file, for CI |
| `XDG_CONFIG_HOME` | where the default key lives (`zbot/publisher.key`) |
| `NO_COLOR` | turns colour off |
| `SOURCE_DATE_EPOCH` | the package time `zbot pack` records |
