# Message components and modals

Each component kind has a type number (table below). Only bots may send them. **Pictures and files
are attachment ids of the same message, never URLs**, and clients never load anything remote to
show a component.

## Classic layout (no V2 flag)

Up to 5 **action rows** at the top level; each holds up to 5 buttons or one select.

```rust
cmd.reply(
    CreateReply::new()
        .content("Pick one")
        .row(CreateActionRow::buttons([
            CreateButton::primary("a", "Option A"),
            CreateButton::secondary("b", "Option B"),
            CreateButton::link("https://zaun.example/help", "Help"),
        ]))
        .row(CreateActionRow::select(
            CreateSelectMenu::strings("colour", &[("Red", "red"), ("Blue", "blue")])
                .placeholder("Colour"),
        )),
)?;
```

`.components(rows)` adds several rows at once. A click arrives as `Interaction::Button`, a
select as `Interaction::Select`, both a `ComponentInteraction`: `custom_id()`, `values()` (what
a select chose), `message()` (the message holding it), and the answers `reply`, `update`
(replace that message), `defer_update` and `show_modal`.

TypeScript:

```ts
interaction.reply({
  content: 'Pick one',
  components: [
    new ActionRowBuilder().addComponents(
      new ButtonBuilder().setCustomId('a').setLabel('Option A').setStyle(ButtonStyle.Primary),
      new ButtonBuilder().setCustomId('b').setLabel('Option B').setStyle(ButtonStyle.Secondary),
      new ButtonBuilder().setURL('https://zaun.example/help').setLabel('Help'),
    ),
    new ActionRowBuilder().addComponents(
      new StringSelectMenuBuilder().setCustomId('colour').setPlaceholder('Colour')
        .addOptions({ label: 'Red', value: 'red' }, { label: 'Blue', value: 'blue' }),
    ),
  ],
});
```

## Components V2

`CreateMessage::v2()` (or `.container(..)`) sets `IS_COMPONENTS_V2`: the message then has no
`content` or embeds, and components carry everything. The flag cannot be removed later.

```rust
cmd.reply(CreateReply::new().container(
    Container::new()
        .accent(0x5865F2)
        .text("## Release 1.2\nEverything new this week.")
        .separator()
        .section(Section::with_button(&["Read the notes"], CreateButton::primary("notes", "Open")))
        .row(CreateActionRow::buttons([CreateButton::success("ok", "Got it")])),
))?;
```

`Section` is not in the prelude: `use zaun_bot::Section;`.

TypeScript:

```ts
interaction.reply({
  components: [
    new ContainerBuilder().setAccentColor(0x5865f2)
      .addTextDisplayComponents(new TextDisplayBuilder().setContent('## Release 1.2\nEverything new this week.'))
      .addSeparatorComponents(new SeparatorBuilder())
      .addSectionComponents(new SectionBuilder()
        .addTextDisplayComponents(new TextDisplayBuilder().setContent('Read the notes'))
        .setButtonAccessory(new ButtonBuilder().setCustomId('notes').setLabel('Open').setStyle(ButtonStyle.Primary)))
      .addActionRowComponents(new ActionRowBuilder().addComponents(
        new ButtonBuilder().setCustomId('ok').setLabel('Got it').setStyle(ButtonStyle.Success))),
  ],
});
```

## Reference

| `type` | Component | Where | Key fields and limits |
|---|---|---|---|
| 1 | Action Row | message, container | 1–5 buttons or 1 select |
| 2 | Button | action row, section accessory | style 1 primary, 2 secondary, 3 success, 4 danger, 5 link (`https://`, confirmed by the reader); label ≤ 80; emoji; `custom_id` for 1–4; premium (6) unsupported |
| 3 | String Select | action row, modal label | ≤ 25 options (label, value, description ≤ 100, emoji, default); placeholder ≤ 150; min/max values 0–25 |
| 4 | Text Input | modal label | style 1 short / 2 paragraph; length 0–4 000; required (default true); value; placeholder ≤ 100 |
| 5–8 | User / Role / Mentionable / Channel Select | action row, modal label | default values; channel types (8) |
| 9 | Section | V2 message, container | 1–3 text displays + a button or thumbnail accessory |
| 10 | Text Display | V2 message, container, section, modal | markdown; ≤ 4 000 scalars per message or modal in all |
| 11 | Thumbnail | section accessory | image attachment; description ≤ 1 024; spoiler |
| 12 | Media Gallery | V2 message, container | 1–10 attachments |
| 13 | File | V2 message, container | one attachment |
| 14 | Separator | V2 message, container | divider; spacing small/large |
| 17 | Container | V2 message | children 1, 9, 10, 12, 13, 14; accent colour; spoiler |
| 18 | Label | modal | label ≤ 45, description ≤ 100, one input |
| 19 | File Upload | modal label | 0–10 files, uploaded by the member as attachments |
| 21 | Radio Group | modal label | 2–10 options |
| 22 | Checkbox Group | modal label | 1–10 options, min/max |
| 23 | Checkbox | modal label | never required |

Message totals: classic ≤ 5 action rows; V2 ≤ 40 components counting nested ones. `custom_id`
is 1–100 bytes, unique per message or modal. Every component may carry a numeric `id` (the host
assigns one when absent).

## Modals

A modal has a `custom_id`, a title (≤ 45) and 1–5 top-level items: **labels** (each wrapping one
input) and text displays.

```rust
let modal = CreateModal::new("report", "Report a problem")
    .text("Tell us what happened. Moderators will read it.")
    .input("Summary", CreateInputText::short("summary").length(5, 80))
    .input("Details", CreateInputText::paragraph("details").required(false))
    .select("Area", CreateSelectMenu::strings("area", &[("Chat", "chat"), ("Voice", "voice")]));
cmd.show_modal(modal)?;
```

Commands and component clicks can open one (`show_modal`). The submit arrives as
`Interaction::Modal`, a `ModalInteraction`: `custom_id()`, `value("summary")` (a text input or
a single choice), `values("area")` (every choice), and the usual answers:

```rust
if let Interaction::Modal(form) = interaction
    && form.custom_id() == "report"
{
    let summary = form.value("summary").unwrap_or_default();
    form.reply(CreateReply::new().content(format!("Got it: {summary}")).ephemeral(true))?;
}
```

TypeScript:

```ts
interaction.showModal(new ModalBuilder().setCustomId('report').setTitle('Report a problem')
  .addTextDisplayComponents(new TextDisplayBuilder().setContent('Tell us what happened. Moderators will read it.'))
  .addTextInput('Summary', new TextInputBuilder().setCustomId('summary').setStyle(TextInputStyle.Short).setMinLength(5).setMaxLength(80))
  .addTextInput('Details', new TextInputBuilder().setCustomId('details').setStyle(TextInputStyle.Paragraph).setRequired(false))
  .addLabelComponents(new LabelBuilder().setLabel('Area').setComponent(
    new StringSelectMenuBuilder().setCustomId('area').addOptions({ label: 'Chat', value: 'chat' }, { label: 'Voice', value: 'voice' }))));
```

The host checks a submission against the modal it showed: required inputs present, lengths and
counts in bounds, choices among the options. A modal can be submitted once, within 15 minutes.
