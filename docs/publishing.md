# Publishing to a registry

A **registry** lists bots so that people can find them and install them by name. It is a
GitHub repository of listings, plus a signed catalog that Zaun hosts and the Zaun app read.
Your bot's source code and packages stay in your own repository.

The Zaun project runs two registries:

- **community-bots**: anyone can submit a bot. A maintainer reviews each change.
- **official-bots**: bots the Zaun project publishes itself.

Anyone can run another one. The steps are the same for every registry; this guide uses
community-bots.

A listing is not a security audit. Hosts still show the owner exactly what your bot asks for,
and the owner decides.

> Status: **new**. `zbot release` and `zbot submit` work today, but the community and official
> registries are not live yet, and no zbot release with these commands exists yet for
> `build-bot.yml` to pin. The URLs below are where they will be.

| Step | Command | How often |
|---|---|---|
| 1. Make a publisher key | `zbot keygen` | once |
| 2. Back it up | | once |
| 3. Pick your app id | `zbot check` | once per bot |
| 4. Release | `zbot release` | every version |
| 5. Upload to a GitHub release | `gh release create`, or `build-bot.yml` | every version |
| 6. Submit | `zbot submit` | every version |
| 7. Open a pull request | `git`, `gh pr create` | every version |
| 8. Review and publish | (the registry does it) | every version |

## What you need

- A bot that builds: see [Getting started (Rust)](getting-started-rust.md). The TypeScript
  path cannot be published yet: `@zaun/bot` is not on npm, so a new TypeScript project
  cannot install it (see [Getting started (TypeScript)](getting-started-ts.md)).
- A public GitHub repository with its source.
- `zbot`. Optionally `zreg`, from the zaun-registry releases, to run the registry's own check.
- The [GitHub CLI](https://cli.github.com) (`gh`) helps with the ids below.

## 1. Make a publisher key

```sh
zbot keygen
```

```
publisher key id: ls6RecUCe49Yw6Jh5lLT2WE3vDNc2qKXmdKU98zRX78
secret key:       /home/alice/.config/zbot/publisher.key (mode 0600)
public key:       /home/alice/.config/zbot/publisher.key.pub
Back up the secret key somewhere safe and keep it private. Hosts pin the key of a bot's first install, so a lost key cannot sign updates of your bots.
For CI, store the whole secret key file as the secret ZBOT_SIGNING_KEY.
```

- The **key id** is your publisher id. Registries list it in your publisher file.
- The secret key is `publisher.key`. Only you may read it (mode 0600). `zbot` refuses to use a
  key file that others can read.
- `publisher.key.pub` is public. Share it freely.
- `zbot keygen` never replaces a key file. Use `-o PATH` to write one somewhere else.
- One key can sign all your bots.

## 2. Back up your key

Hosts remember the key that signed the first version of your bot they installed. Every
update must be signed by the same key. If you lose the key, you cannot update your bots:
every host must reinstall them.

- Keep a copy of `publisher.key` offline, for example in a password manager or on an
  encrypted drive.
- Never commit it, paste it into an issue, or send it to anyone. `zbot` warns when you write
  a key inside a Git working tree.
- For GitHub Actions, store the whole file as the secret `ZBOT_SIGNING_KEY`.

## 3. Pick your app id

Every bot has an `app_id` in `zaun-bot.toml`, in reverse-DNS form. It must sit under a
**namespace** you hold:

- `io.github.<your login>`: yours once you claim it in your publisher file and that change
  is merged. `zbot submit` writes the claim for you. Use this unless you own a domain. Example: `io.github.alice.weather`.
- A domain you own, reversed: `org.example` for `example.org`. Serve the file
  `https://example.org/.well-known/zaun-publisher.txt` with your key id on its own line:

  ```
  # Zaun publisher keys for example.org
  ls6RecUCe49Yw6Jh5lLT2WE3vDNc2qKXmdKU98zRX78
  ```

The first publisher to hold a namespace keeps it. `chat.zaun` and `org.zaun` belong to the
official registry.

`zbot new` writes the placeholder `com.example.<name>`. Nobody can prove an example domain
(`com.example`, `org.example`, `*.example`, `*.test`), so a registry refuses its first
release; `zbot check`, `zbot release` and `zbot submit` warn about it. Pass
`zbot new <name> --app-id io.github.<login>.<name>`, or change `app_id` before you release.

Check the manifest with the same rules a host uses:

```sh
zbot check
```

```
Weather 0.1.0 (io.github.alice.weather)
  manifest passes the host's rules; world zaun:bot/bot@0.2.0 is supported
```

## 4. Release

Push the commit you are releasing, then build and release it:

```sh
zbot build
zbot release --source-repo alice/zaun-weather --source-rev "$(git rev-parse HEAD)" \
  --repo-id "$(gh api repos/alice/zaun-weather --jq .id)"
```

```
wrote dist/io.github.alice.weather-0.1.0.zbot (signed by ls6RecUCe49Yw6Jh5lLT2WE3vDNc2qKXmdKU98zRX78)

The releases.toml row (`zbot submit --url` sets url to where you upload the file):

[[release]]
version = "0.1.0"
channel = "stable"
url = "https://github.com/alice/zaun-weather/releases/download/v0.1.0/io.github.alice.weather-0.1.0.zbot"
sha3 = "76c1a00f713b6397e9cda6dc434666916263ddc9051ceb0cab84a09121517aa6"
…
```

`zbot release` packs the bot, signs it with your key, and runs every check a registry runs on
the file. It writes two files to `dist/`:

- `<app_id>-<version>.zbot`, the signed package;
- `<app_id>-<version>.release.toml`, a small record of the source repository, commit and
  repository id. `zbot submit` reads it from next to the package.

Notes:

- `--source-rev` is the full commit id the package was built from. Reviewers see a link to
  the changes since your last release, so push the commit first.
- `--repo-id` is your repository's numeric GitHub id. Registries use it to notice a renamed or
  replaced repository.
- The version decides the channel. `1.2.0` is stable; `1.2.0-beta.1` is a prerelease.
- `zbot release` never replaces a package in `dist/`. A version is released once.

To see the result in plain words, as a host owner would:

```sh
zbot verify dist/io.github.alice.weather-0.1.0.zbot
zbot inspect dist/io.github.alice.weather-0.1.0.zbot
```

## 5. Upload it to a GitHub release

The registry downloads your package from a release of the repository in your listing. The
URL must look like
`https://github.com/<owner>/<repo>/releases/download/<tag>/<file>`.

Tag the commit you released, the one you passed as `--source-rev`, then create the release
with both files:

```sh
git tag v0.1.0 && git push origin v0.1.0
gh release create v0.1.0 dist/io.github.alice.weather-0.1.0.zbot \
  dist/io.github.alice.weather-0.1.0.release.toml \
  --verify-tag --title v0.1.0 --notes "Signed Zaun bot package."
```

Never replace or delete the file after you submit it. The registry checks it against the
digest in your pull request, and keeps its own copy once the change is merged. Turning on
immutable releases in your repository's settings prevents accidents.

### Or let GitHub Actions do it

The reusable workflow `build-bot.yml` from zaun-registry builds, signs, attests and releases
your bot on every version tag. Add this to your bot's repository as
`.github/workflows/release.yml`:

```yaml
on:
  push:
    tags: ["v*"]
permissions: {}
jobs:
  release:
    permissions:
      contents: write
      id-token: write
      attestations: write
    uses: zaunchat/zaun-registry/.github/workflows/build-bot.yml@<commit sha> # <tag>
    with:
      zbot-version: "<zbot version>"
      zbot-sha256: "<SHA-256 of zbot-v<version>-x86_64-unknown-linux-musl.tar.gz>"
```

Then, in your repository's settings:

- create an Environment named `zbot-release`, allow only tags matching `v*`, and add the
  secret `ZBOT_SIGNING_KEY` with the whole text of your key file;
- turn on immutable releases.

Push a tag such as `v0.1.0`. The tag must be `v` plus the version in `zaun-bot.toml`. The
build job installs your dependencies and builds with no secrets. Only the release job can
read your key. When it is done, its summary prints the commands for step 6. Download the
package and its record first:

```sh
gh release download v0.1.0 --repo alice/zaun-weather --pattern 'io.github.alice.weather-0.1.0.*'
```

The workflow also makes a build provenance attestation for the package. The registry tools
do not check it yet.

## 6. Submit

Fork [community-bots](https://github.com/zaunchat/community-bots) and clone your fork. The
community registry refuses app ids that the official registry lists, so `zbot submit` needs
the official catalog. Download it next to your fork (or into it: the fork's `.gitignore`
keeps it out of Git):

```sh
curl -fsSL -o ../catalog.json https://zaunchat.github.io/official-bots/catalog.json
curl -fsSL -o ../catalog.json.sig https://zaunchat.github.io/official-bots/catalog.json.sig
```

`zbot submit` finds `../catalog.json` (or `catalog.json` in the fork) by itself, and checks
it with `policy.official.key` from the fork's `registry.toml`. Pass `--official <file>` if
you saved it elsewhere. Without an official catalog it refuses before writing anything.

**The first time**, give your GitHub login and numeric account id. `gh api users/<login> --jq
.id` prints the id.

```sh
zbot submit --registry . --package ../zaun-weather/dist/io.github.alice.weather-0.1.0.zbot \
  --url https://github.com/alice/zaun-weather/releases/download/v0.1.0/io.github.alice.weather-0.1.0.zbot \
  --publisher alice --github-login alice --github-id 583231
```

```
created publishers/alice.toml
created bots/io.github.alice.weather/listing.toml
created bots/io.github.alice.weather/README.md
created bots/io.github.alice.weather/releases.toml
added release 0.1.0 of io.github.alice.weather
…
error[E-LICENSE] bots/io.github.alice.weather/listing.toml: "TODO" is not an SPDX expression: unknown term
  hint: Use an SPDX identifier or expression, like MIT or Apache-2.0.
error[E-PARSE] bots/io.github.alice.weather/listing.toml: listing.toml still has TODO(zbot) on line 5, 7, 10
  hint: Do what each TODO(zbot) line asks and delete the mark, then run `zbot submit` again.
```

These errors are expected, and `zbot submit` prints no Git steps until they are fixed. It
wrote starter files:

- `publishers/alice.toml`: your publisher file, with you as its maintainer, your
  `io.github.<login>` namespace and your key. Change `name` to your display name if you like.
- `bots/<app_id>/listing.toml`: how the bot is presented. Fill in each line marked
  `TODO(zbot)`: the summary, 1 to 3 categories and the licence. You can add tags, links, an
  icon, screenshots, commands and a `[why]` table that explains each permission.
- `bots/<app_id>/README.md`: the bot's page in the marketplace. Say what it does, its
  commands, and why it needs each permission.
- `bots/<app_id>/releases.toml`: the release row. Never edit it by hand.

Delete each `TODO(zbot)` mark when it is done, then run the same `zbot submit` command again.
It changes nothing that is already there, and checks the whole registry again:

```
release 0.1.0 of io.github.alice.weather is already listed with this file
```

`zreg validate` runs the same whole-tree check, and also reads each `README.md` as the
marketplace shows it: text that is not UTF-8 or that holds a hidden text-direction character
is an error, and so is an `https://` link to an IP address, a port or a user name. `zbot
submit` does not run these README checks yet, so run `zreg validate` before you open the pull
request if you can. On a community registry it fetches the official catalog itself, or takes
`--official ../catalog.json`. The pull request check does more: it also checks who opened the
change, downloads your package, and makes sure merged rows did not change.

When everything passes, `zbot submit` prints the Git commands for the next step. Until your
publisher has a merged release, that includes the publisher-file-first pull request below.

**Later releases** need only `--registry`, `--package`, `--url` and `--publisher`, as long
as the official catalog is still next to your fork. Download it again when it is older than
about a month, since a catalog expires.

## 7. Open the pull request

**A new publisher opens two pull requests.** A key cannot sign a release in the pull request
that adds it. So the first pull request holds only your publisher file:

```sh
git switch -c publisher-alice
git add publishers/alice.toml
git commit -m "Add publisher alice"
git push -u origin publisher-alice
gh pr create --fill
```

After it merges, bring your fork's `main` up to date, then open the second pull request with
the bot:

```sh
git remote add upstream https://github.com/zaunchat/community-bots   # once
git switch main && git pull --rebase upstream main
git switch -c io.github.alice.weather-0.1.0
git add bots/io.github.alice.weather
git commit -m "Add io.github.alice.weather 0.1.0"
git push -u origin io.github.alice.weather-0.1.0
gh pr create --fill
```

Rules for every pull request:

- one bot per pull request, plus your own publisher file if needed;
- never change `.github/`, `registry.toml`, `advisories/` or `collections/`;
- never commit a key file.

## 8. Review and publish

- The check `zaun-registry/validate` runs on your pull request. It downloads your package
  from your release and checks it again: the signature, your key, the manifest, the version
  order and your right to change the files. It never runs your bot.
- A review comment lists what the release asks for, what changed since the last release,
  new network hosts, the size and the signing key, with a link to the source changes.
- The labels `expands-permissions`, `new-publisher` and `new-bot` mark changes that need a
  closer look.
- A registry maintainer reviews and approves. A push after the approval needs a new one.

After the merge, the registry copies your package into its own GitHub releases, checks the
copy, and signs a new catalog. Your bot is listed a few minutes later. Hosts download the
registry's copy, not yours.

## Updates

An update is the same flow with a higher version: raise `version` in `zaun-bot.toml`, then
release, upload, submit and open one pull request.

- A new version must be higher than every earlier version of its channel, and every earlier
  stable version.
- Never edit a release row once it is merged.
- If the update asks for more permissions or network hosts, the review says so. Hosts keep
  running the old version until the owner approves the new request.
- Sign every update with the same key.

## Yanking a release

To withdraw a version, set `yanked` on its row in `bots/<app_id>/releases.toml`, and open a
pull request:

```toml
[[release]]
version = "0.1.0"
…
yanked = "Crashes on start. Use 0.2.0."
```

A yanked release is never offered as the latest version. A host installs it only when someone
names that version and confirms. It stays in the history, and a yank cannot be undone. It does not remove the bot from hosts that already run it.

For a security problem, also report it privately to the registry, so the maintainers can
publish an advisory. Hosts show advisories to their operators.

## Changing or losing your key

Hosts treat a new key as a new bot. Every host must reinstall your bot after a key change.

1. Make a new key with `zbot keygen -o <new path>`.
2. Open a pull request to your publisher file. Add the new key:

   ```toml
   [[keys]]
   id = "<new key id>"
   added = "2026-12-04"
   status = "active"
   ```

   Set the old key's status in the same pull request. Use `"retired"` if you lost it, or
   `"revoked"` with `revoked = "<date>"` if it leaked. A status only moves forward: active,
   retired, revoked. Key rows are never removed.
3. After it merges, release with the new key. In the pull request, say why the key changed. A
   registry maintainer must apply the `key-transition` label.

If the old key leaked, report it privately to the registry first. A maintainer publishes an
advisory that lists the revoked key. A revoked key's releases are never offered as the latest
version, and hosts refuse to install them from that registry, even by version. Hosts that
already run one show a warning and keep running it.

## Common errors

| Code | What to do |
|---|---|
| `E-KEY-FILE` | No key was found, or the file is damaged, the wrong kind, or readable by others. Run `zbot keygen`, pass `--key`, or `chmod 600` the file. |
| `E-KEY-UNKNOWN` | The package is signed by a key that is not active in your publisher file. Add the key in its own pull request first. |
| `E-KEY-CHANGED` | The key differs from your last release. See "Changing or losing your key". |
| `E-SOURCE-REPO` | The release needs your repository's numeric id. Pass `--repo-id`. |
| `E-ARTIFACT-URL` | The URL is not a release download of the repository in your listing. |
| `E-CHANNEL` | `--channel` does not match the version. A pre-release part makes it a prerelease. |
| `E-VERSION-ORDER` | The version is not higher than an earlier one, or the same version was submitted with another file. |
| `E-OWNERSHIP` | You are not a maintainer of this publisher on the registry's `main`, or your publisher file is not merged yet. |
| `E-FETCH` | A download failed. On a community registry, download `catalog.json` and `catalog.json.sig` next to your fork, or pass `--official FILE`. |
| `E-PARSE`, `E-README` | A `TODO(zbot)` mark is left, or a file does not parse. `E-README` also means the README is not UTF-8 or holds a hidden text-direction character. |
| `E-LINK` | A README link breaks the link rules, such as an IP address, a port or a user name. As a warning: a relative, `#anchor`, `http:` or `mailto:` link, which the marketplace shows as plain text. |

Every error comes with a hint that says what to do. The [zbot reference](zbot-cli.md) lists
every command and option.
