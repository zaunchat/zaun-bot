// A word filter on `onReview`, in TypeScript: a post or edit with a blocked word is refused
// (its sender sees the reason), one with a flagged word is published and reported to the
// moderators. The word lists are the owner's settings.
//
// Members holding MANAGE_MESSAGES in the channel are let through. The host reviews everyone,
// moderators and the owner included; skipping them is this bot's choice, made from the
// author's permissions the item carries.
//
// Display names too: on `guildMemberAdd` and `guildMemberUpdate`, a name with a blocked word gets
// `name_action` (`kick`, `timeout` or `report`), and a flagged one is reported. Bots, the bot
// itself and members whose highest role is not below the bot's are left alone; where the bot
// cannot read the roles, the host refuses them (and always the owner), and a refusal is logged
// and reported, never retried.
// Reports go to the bot's log and to `name_log_channel` when set.
import {
  Client, PermissionFlagsBits, Verdict, ZaunAPIError, authorHas, userMention, type GuildMember, type ReviewItem,
} from '@zaun/bot';

const client = new Client();
/** The last name checked per member: `guildMemberUpdate` also comes for a custom status change. */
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

/**
 * Whether the bot ranks above `member`, read from the host now; `undefined` when the host cannot
 * say (hosts that do not offer the role list yet answer `UNSUPPORTED`). Then the host decides: it
 * refuses the action on a member at or above the bot, and on the owner.
 */
async function outranks(member: GuildMember): Promise<boolean | undefined> {
  if (!client.user) return undefined;
  try {
    await client.community.roles.fetch();
    const me = await client.community.members.fetch(client.user.id, { force: true });
    return (me.roles.highest?.position ?? 0) > (member.roles.highest?.position ?? 0);
  } catch {
    return undefined;
  }
}

/** Applies `name_action` (or a report); what happened. `reset` and `ban` only report: zaun:bot has no call for them yet. */
async function act(action: string, member: GuildMember, word: string): Promise<string> {
  const reason = `display name contains "${word}"`;
  try {
    if (action === 'kick') {
      await member.kick(reason);
      return 'kicked';
    }
    if (action === 'timeout') {
      const minutes = Number(client.config.get('name_timeout_minutes') ?? '10') || 10;
      await member.timeout(minutes * 60_000, reason);
      return 'timed out';
    }
    if (action !== 'report') client.log.warn(`name_action "${action}" is not available to bots yet; only reporting`);
    return 'reported';
  } catch (e) {
    const code = e instanceof ZaunAPIError ? e.code : String(e);
    client.log.info(`could not act on ${member.id}: ${code}`);
    return `not acted on (${code})`;
  }
}

async function checkName(member: GuildMember): Promise<void> {
  if (member.user.bot || member.id === client.user?.id || seen.get(member.id) === member.displayName) return;
  if (seen.size >= 1_000) seen.clear();
  seen.set(member.id, member.displayName);
  const name = member.displayName.toLowerCase();
  const blocked = find(client.config.get('blocked_words'), name);
  const word = blocked ?? find(client.config.get('flagged_words'), name);
  if (word === undefined) return;
  if ((await outranks(member)) === false) {
    client.log.info(`name of ${member.id} left alone: not below the bot`);
    return;
  }
  const action = blocked !== undefined ? (client.config.get('name_action') ?? 'report').trim() : 'report';
  const line = `${userMention(member.id)} (${member.displayName}): display name has "${word}"; ${await act(action, member, word)}`;
  client.log.info(line);
  const id = (client.config.get('name_log_channel') ?? '').trim();
  if (id === '') return;
  try {
    const channel = await client.channels.fetch(id);
    if (channel.isTextBased()) await channel.send({ content: line, silent: true });
  } catch (e) {
    client.log.info(`could not post to the log channel: ${e instanceof ZaunAPIError ? e.code : e}`);
  }
}

client.on('guildMemberAdd', (member) => {
  // Joined (again): its name is checked afresh.
  seen.delete(member.id);
  return checkName(member);
});
client.on('guildMemberUpdate', (_old, member) => checkName(member));

client.onReview((item) => {
  if (authorHas(item, PermissionFlagsBits.ManageMessages)) return Verdict.allow();
  const text = visibleText(item);
  if (words(client.config.get('blocked_words')).some((w) => text.includes(w))) {
    return Verdict.block('Your message has a word this community does not allow.');
  }
  const flagged = words(client.config.get('flagged_words')).find((w) => text.includes(w));
  if (flagged !== undefined) return Verdict.flag(`contains "${flagged}"`);
  return Verdict.allow();
});

export default client;
