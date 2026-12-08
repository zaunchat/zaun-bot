// A word filter on `onReview`, in TypeScript: a post or edit with a blocked word is refused
// (its sender sees the reason), one with a flagged word is published and reported to the
// moderators. The word lists are the owner's settings.
//
// Members holding MANAGE_MESSAGES in the channel are let through. The host reviews everyone,
// moderators and the owner included; skipping them is this bot's choice, made from the
// author's permissions the item carries.
//
// Display names too: on `memberAdd` and `memberUpdate`, a name with a blocked word gets
// `name_action` (`kick`, `timeout` or `report`), and a flagged one is reported. Bots, the bot
// itself and members whose highest role is not below the bot's are left alone; where the bot
// cannot read the roles, the host refuses them (and always the owner), and a refusal is logged
// and reported, never retried.
// Reports go to the bot's log and to `name_log_channel` when set.
import { Bot, PermissionFlagsBits, Verdict, ZaunError, authorHas, userMention, type EventContext, type Member, type ReviewItem, type wit } from '@zaun/bot';

const bot = new Bot();
let me: string | undefined;
/** The last name checked per member: `memberUpdate` also comes for a custom status change. */
const seen = new Map<string, string>();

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

/** The first word of `list` in `text`. */
function find(list: string | undefined, text: string): string | undefined {
  return words(list).find((w) => text.includes(w));
}

/** The position of the highest of `roleIds` among `roles` (0: `@everyone` only). */
function top(roles: wit.Role[], roleIds: string[]): number {
  return Math.max(0, ...roles.filter((r) => roleIds.includes(r.roleId)).map((r) => r.position));
}

/**
 * Whether the bot ranks above `member`, read from the host now; `undefined` when the host cannot
 * say (hosts that do not offer `listRoles` yet answer `UNSUPPORTED`). Then the host decides: it
 * refuses the action on a member at or above the bot, and on the owner.
 */
function outranks(member: Member): boolean | undefined {
  if (me === undefined) return undefined;
  try {
    const roles = bot.community.listRoles();
    return top(roles, bot.community.getMember(me).roleIds) > top(roles, member.roleIds);
  } catch {
    return undefined;
  }
}

/** Applies `name_action` (or a report); what happened. `reset` and `ban` only report: zaun:bot has no call for them yet. */
function act(action: string, member: Member, word: string): string {
  const reason = `display name contains "${word}"`;
  try {
    if (action === 'kick') {
      member.kick(reason);
      return 'kicked';
    }
    if (action === 'timeout') {
      const minutes = Number(bot.config.get('name_timeout_minutes') ?? '10') || 10;
      member.timeout(Date.now() + minutes * 60_000, reason);
      return 'timed out';
    }
    if (action !== 'report') bot.log.warn(`name_action "${action}" is not available to bots yet; only reporting`);
    return 'reported';
  } catch (e) {
    const code = e instanceof ZaunError ? e.code : String(e);
    bot.log.info(`could not act on ${member.memberId}: ${code}`);
    return `not acted on (${code})`;
  }
}

function checkName(member: Member, ctx: EventContext): void {
  if (member.bot || ctx.isMe(member.memberId) || seen.get(member.memberId) === member.displayName) return;
  if (seen.size >= 1_000) seen.clear();
  seen.set(member.memberId, member.displayName);
  const name = member.displayName.toLowerCase();
  const blocked = find(bot.config.get('blocked_words'), name);
  const word = blocked ?? find(bot.config.get('flagged_words'), name);
  if (word === undefined) return;
  if (outranks(member) === false) {
    bot.log.info(`name of ${member.memberId} left alone: not below the bot`);
    return;
  }
  const action = blocked !== undefined ? (bot.config.get('name_action') ?? 'report').trim() : 'report';
  const line = `${userMention(member.memberId)} (${member.displayName}): display name has "${word}"; ${act(action, member, word)}`;
  bot.log.info(line);
  const channel = (bot.config.get('name_log_channel') ?? '').trim();
  if (channel === '') return;
  try {
    ctx.send(channel, { content: line, silent: true });
  } catch (e) {
    bot.log.info(`could not post to the log channel: ${e instanceof ZaunError ? e.code : e}`);
  }
}

bot.on('ready', (ready) => {
  me = ready.memberId;
});
bot.on('memberAdd', (member, ctx) => {
  // Joined (again): its name is checked afresh.
  seen.delete(member.memberId);
  checkName(member, ctx);
});
bot.on('memberUpdate', checkName);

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
