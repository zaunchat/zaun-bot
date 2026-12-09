# Packaging, signing and updates

## The `.zbot` file

```
"ZBOT" ‖ 0x01 ‖ header ‖ signature ‖ manifest JSON ‖ component
```

Each variable part is length-prefixed (`u32`, big-endian). The **header** is the canonical
encoding of `BotPackage`:

| # | Field | Content |
|---|---|---|
| 1 | format | `0x01` |
| 2 | package_format | `zaun-bot/v1` |
| 3 | app_id | from the manifest |
| 4 | version | from the manifest |
| 5 | publisher_key | composite ML-DSA-65 + Ed25519 public key (1 985 bytes) |
| 6 | world | `zaun:bot/bot@0.6.0` |
| 7 | manifest_sha3 | SHA3-256 of the manifest bytes |
| 8 | component_sha3 | SHA3-256 of the component bytes |
| 9 | created_at | ms |

The signature (3 374 bytes) is the publisher key's composite signature over the header, with
context `zaun/v1/bot-package`. A host verifies it and both hashes before reading the manifest or
compiling anything. Limits: header ≤ 4 KiB, manifest ≤ 64 KiB, component ≤ 64 MiB.

## Signing

Publisher keys use the same post-quantum composite scheme as every other Zaun key, so a package
signature stays trustworthy against a future quantum attacker.

```sh
zbot keygen                    # once: ~/.config/zbot/publisher.key (mode 0600) and its .pub
zbot pack                      # signs with your key; --key PATH picks another one
zbot sign bot.zbot             # signs an existing package (unsigned or signed by another key)
zbot verify bot.zbot           # every check a registry runs on the file, in plain words
```

`zbot keygen` prints the key id: that is your publisher id. It never overwrites a key file.
In CI, put the whole key file in the secret `ZBOT_SIGNING_KEY`; `zbot` reads it from there when
no `--key` is given. No command prints the key.

`zbot pack --unsigned` still writes a development package with a zero signature (and a zero
publisher key). Hosts load it only with `allow_unsigned = true`, its bot card says "unsigned",
and registries refuse it.

## Publishing to a registry

A registry lists your bot so people can find and install it by name. In short:

```sh
zbot release --source-repo OWNER/NAME --source-rev "$(git rev-parse HEAD)" \
  --repo-id "$(gh api repos/OWNER/NAME --jq .id)"
# upload dist/<app_id>-<version>.zbot to a GitHub release of OWNER/NAME, then, in your fork
# of the registry:
zbot submit --registry . --package <path to the .zbot> \
  --url https://github.com/OWNER/NAME/releases/download/<tag>/<app_id>-<version>.zbot \
  --publisher <handle>
```

[Publishing to a registry](publishing.md) walks through every step: keys and backups, app
ids, GitHub releases, the first submission, review, updates, yanking and key changes. The
[zbot reference](zbot-cli.md) lists every option.

## Installing

- **Operator:** `zaun-host bot install --community <id> weather-1.2.0.zbot` (or an `https://`
  URL the CLI downloads). The CLI shows the grant review and asks for confirmation.
- **Owner:** upload the package as an attachment and run `bot.install` from the client's bot
  settings, which shows the same review.

## Updates

- The host **pins the publisher key** at install. An update must be signed by the same key and
  carry a higher version; anything else is refused.
- An update that asks for nothing beyond the current grants replaces the running version.
- One that asks for more stays **pending** until the owner grants the new request; the old
  version keeps running. The previous version is kept for rollback.
- With `update_url` in the manifest and the operator's `allow_update_checks = true`, the host
  can look for new versions itself; otherwise updates are installed like new packages.

Keep your publisher key offline and backed up: losing it means communities must reinstall a bot
signed with a new key.
