// A word filter on `onReview`, in TypeScript: a post or edit with a blocked word is refused
// (its sender sees the reason), one with a flagged word is published and reported to the
// moderators. The word lists are the owner's settings.
//
// Members holding MANAGE_MESSAGES in the channel are let through. The host reviews everyone,
// moderators and the owner included; skipping them is this bot's choice, made from the
// author's permissions the item carries.
import { Bot, PermissionFlagsBits, Verdict, authorHas, type ReviewItem } from '@zaun/bot';

const bot = new Bot();

/** `"a, B ,c"` → `["a", "b", "c"]`. */
function words(list: string | undefined): string[] {
  return (list ?? '')
    .split(',')
    .map((w) => w.trim().toLowerCase())
    .filter((w) => w.length > 0);
}

/** Everything a reader would see: the text and the embeds' titles, descriptions and fields. */
function visibleText(item: ReviewItem): string {
  const parts = [item.content];
  for (const e of item.embeds) {
    if (e.title) parts.push(e.title);
    if (e.description) parts.push(e.description);
    for (const f of e.fields) parts.push(`${f.name} ${f.value}`);
  }
  return parts.join('\n').toLowerCase();
}

bot.onReview((item) => {
  if (authorHas(item, PermissionFlagsBits.ManageMessages)) return Verdict.allow();
  const text = visibleText(item);
  if (words(bot.config.get('blocked_words')).some((w) => text.includes(w))) {
    return Verdict.block('Your message has a word this community does not allow.');
  }
  const flagged = words(bot.config.get('flagged_words')).find((w) => text.includes(w));
  if (flagged !== undefined) return Verdict.flag(`contains "${flagged}"`);
  return Verdict.allow();
});

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
