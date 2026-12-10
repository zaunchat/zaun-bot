# Embeds

Embeds are rich cards attached to a message (Zaun specification §8.5), with Discord's fields:

```rust
EmbedBuilder::new()
    .title("Build #412 passed")
    .url("https://ci.example.org/412")
    .description("All 1 204 tests green.")
    .color(0x2ECC71)
    .field("Duration", "6 min", true)
    .field("Commit", "`995900c`", true)
    .footer("CI bot");
```

TypeScript:

```ts
new EmbedBuilder()
  .setTitle('Build #412 passed')
  .setURL('https://ci.example.org/412')
  .setDescription('All 1 204 tests green.')
  .setColor(0x2ecc71)
  .addFields({ name: 'Duration', value: '6 min', inline: true }, { name: 'Commit', value: '`995900c`', inline: true })
  .setFooter({ text: 'CI bot' });
```

| Field | Limit |
|---|---|
| title | ≤ 256 |
| description | ≤ 4 096 |
| fields | ≤ 25; name ≤ 256, value ≤ 1 024 |
| author name / footer text | ≤ 256 / ≤ 2 048 |
| per message | ≤ 10 embeds, ≤ 6 000 scalars of text in all |

Rules that differ from Discord:

- **Pictures** (`image`, `thumbnail`, author and footer icons) are **attachment ids of the same
  message**, uploaded with `zaun_bot::messages::upload` (TypeScript: `messages.upload` from
  `@zaun/bot/raw`) (capability `attachments`), never URLs.
  No reader's client ever fetches a third-party image, which would reveal its address.
- **Links** (`url`, author url) are `https://` only, with no user name or password, and open only
  when a reader clicks them.
- An embed must show something: a title, description, author, footer, picture or field.
- Embeds need `EMBED_LINKS`.
