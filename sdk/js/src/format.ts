/**
 * Markdown and text helpers (discord.js's formatters, plus what bots keep writing). Zaun clients
 * render Discord-flavoured Markdown; a backslash keeps the next character as typed. There is no
 * timestamp tag (`<t:…>`): write times as text ({@link utc}, {@link ago}).
 */

/** The text that shows a channel reference: `<#id>`. Links to it; notifies nobody. */
export function channelMention(channelId: string): string {
  return `<#${channelId}>`;
}

const INLINE = /[\\*_~`|<[@]/g;
const LINE_START = /^(\s*)([#>-])/gm;

/**
 * `text` with every Markdown character escaped, so it shows exactly as typed (names, titles,
 * anything a member wrote). Also defuses `@everyone` and mention tags.
 */
export function escapeMarkdown(text: string): string {
  return text.replace(INLINE, '\\$&').replace(LINE_START, '$1\\$2');
}

/** `**text**`. */
export const bold = (text: string): string => `**${text}**`;
/** `*text*`. */
export const italic = (text: string): string => `*${text}*`;
/** `__text__`. */
export const underline = (text: string): string => `__${text}__`;
/** `~~text~~`. */
export const strikethrough = (text: string): string => `~~${text}~~`;
/** `||text||`: hidden until clicked. */
export const spoiler = (text: string): string => `||${text}||`;
/** `-# text`: small, muted text. */
export const subtext = (text: string): string => `-# ${text}`;

/** Inline code; line breaks become spaces, and text holding a backtick gets double backticks. */
export function inlineCode(text: string): string {
  const line = text.replace(/[\r\n]/g, ' ');
  return line.includes('`') ? `\`\` ${line} \`\`` : `\`${line}\``;
}

/** A fenced code block (`codeBlock('json', text)` or `codeBlock(text)`); inner fences are broken. */
export function codeBlock(langOrText: string, text?: string): string {
  const [lang, body] = text === undefined ? ['', langOrText] : [langOrText, text];
  const safe = body.replaceAll('```', '`​``');
  return `\`\`\`${lang}\n${safe}${safe.endsWith('\n') ? '' : '\n'}\`\`\``;
}

/** Each line as a quote (`> `). */
export function quote(text: string): string {
  return text.split('\n').map((l) => `> ${l}`).join('\n');
}

/** `[label](url)`: a masked link (`https://`; clients ask before opening it). */
export function hyperlink(label: string, url: string): string {
  return `[${label.replace(/[[\]]/g, '')}](${url})`;
}

/** `'1 vote'`, `'2 votes'`, `'0 votes'`. */
export function plural(n: number | bigint, one: string, many: string): string {
  return `${n} ${n == 1 ? one : many}`;
}

/** `text` cut to at most `max` Unicode scalars (Zaun's unit), ending in `…` when cut. */
export function truncate(text: string, max: number): string {
  const chars = [...text];
  if (chars.length <= max) return text;
  return max <= 0 ? '' : chars.slice(0, max - 1).join('') + '…';
}

/** `template` with each `{key}` replaced: `fill('Hi {member}', { member: userMention(id) })`. */
export function fill(template: string, values: Record<string, string>): string {
  return template.replace(/\{(\w+)\}/g, (m, key: string) => values[key] ?? m);
}

/**
 * The items of a list a member typed: split on `|` or `;` when the text holds either (so items
 * may contain commas), else on `,`; trimmed, empties dropped.
 */
export function splitList(text: string): string[] {
  return text.split(/[|;]/.test(text) ? /[|;]/ : ',').map((s) => s.trim()).filter(Boolean);
}

/** `**key:** value` lines: the body of a log or details embed. */
export function keyValues(pairs: Record<string, string> | [string, string][]): string {
  const list = Array.isArray(pairs) ? pairs : Object.entries(pairs);
  return list.map(([k, v]) => `**${k}:** ${v}`).join('\n');
}

const MENTION = /^<@!?([A-Za-z0-9_-]{21}[AQgw])>$/;
const ID = /^[A-Za-z0-9_-]{21}[AQgw]$/;

/** A member id from what a member typed: a bare id or a mention (`<@id>`, `<@!id>`). */
export function parseMemberId(text: string): string | undefined {
  const t = text.trim();
  const m = MENTION.exec(t);
  if (m) return m[1];
  return ID.test(t) ? t : undefined;
}

/** Ordinary colours for embeds and containers, the same in the Rust SDK. */
export const Colors = {
  Red: 0xe03131,
  Orange: 0xf08c00,
  Yellow: 0xf59f00,
  Green: 0x2f9e44,
  Blue: 0x1c7ed6,
  Violet: 0x7048e8,
  Gray: 0x868e96,
} as const;

/**
 * Up to 25 autocomplete choices for what was typed, from `[name, value]` pairs or plain names:
 * names starting with `query` first, then names containing it, case ignored, in order.
 */
export function suggest(query: string, items: readonly (string | readonly [string, string | number])[]): { name: string; value: string | number }[] {
  const q = query.trim().toLowerCase();
  const all = items.map((it) => (typeof it === 'string' ? [it, it] as const : it));
  const starts = all.filter(([n]) => n.toLowerCase().startsWith(q));
  const contains = all.filter(([n]) => !n.toLowerCase().startsWith(q) && n.toLowerCase().includes(q));
  return [...starts, ...contains].slice(0, 25).map(([name, value]) => ({ name, value }));
}
