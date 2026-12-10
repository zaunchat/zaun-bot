/** Typed wrappers over the host imports. Errors are thrown as {@link ZaunError}. */

import type * as wit from 'zaun:bot/types@1.1.0';
import type { CommandLike } from './builders/command.js';
import { call } from './errors.js';
import { HttpError, httpCall } from './http-error.js';
import { closeStream, fetchStream, readStream } from './raw/http-stream.js';
import { toBody, type MessagePayload } from './message.js';
import * as w from './wit.js';
import { Member, member } from './member.js';
import { Message, message } from './message-object.js';
import { ban, bulkDelete, purge, unban } from './moderation.js';

/** A pinned message (`messages.pins`). */
export interface PinnedMessage {
  /** When it was pinned, ms since the epoch. */
  pinnedAt: number;
  /** The member who pinned it. */
  pinnedBy: string;
  message: Message;
}

/** Messages and reactions in channels the bot can see. */
export const messages = {
  /** Posts a message; returns its id. */
  send(channelId: string, payload: MessagePayload, options: { replyTo?: string } = {}): string {
    return call(() => w.messages.send(channelId, toBody(payload), options.replyTo));
  },
  /** Edits one of the bot's messages. */
  edit(channelId: string, messageId: string, payload: MessagePayload): void {
    call(() => w.messages.edit(channelId, messageId, toBody(payload)));
  },
  delete(channelId: string, messageId: string): void {
    call(() => w.messages.delete(channelId, messageId));
  },
  react(channelId: string, messageId: string, emoji: string): void {
    call(() => w.messages.react(channelId, messageId, emoji));
  },
  unreact(channelId: string, messageId: string, emoji: string): void {
    call(() => w.messages.unreact(channelId, messageId, emoji));
  },
  /** Up to `limit` (1–100) messages before the sequence `before`. */
  history(channelId: string, options: { before?: number; limit?: number } = {}): Message[] {
    const before = options.before === undefined ? undefined : BigInt(options.before);
    return call(() => w.messages.history(channelId, before, options.limit ?? 50)).map((m) => message(m));
  },
  /**
   * A direct message to `memberId` (capability `dms`): opens the DM when needed. Returns the
   * DM's channel id and the message id.
   */
  dm(memberId: string, payload: MessagePayload): { channelId: string; messageId: string } {
    const [channelId, messageId] = call(() => w.messages.dm(memberId, toBody(payload)));
    return { channelId, messageId };
  },
  /** Pins a message (`PIN_MESSAGES`; at most 250 per channel). Pinning a pinned one changes nothing. */
  pin(channelId: string, messageId: string): void {
    call(() => w.messages.pin(channelId, messageId));
  },
  /** Unpins a message (`PIN_MESSAGES`). */
  unpin(channelId: string, messageId: string): void {
    call(() => w.messages.unpin(channelId, messageId));
  },
  /**
   * Up to `limit` (1–50) pins of a channel, newest first, pinned before `before` (ms); the
   * next page is `before` the last one's `pinnedAt`, and an empty page is the end.
   */
  pins(channelId: string, options: { before?: number; limit?: number } = {}): PinnedMessage[] {
    const before = options.before === undefined ? undefined : BigInt(options.before);
    return call(() => w.messages.pins(channelId, before, options.limit ?? 50)).map((p) => ({
      pinnedAt: Number(p.pinnedAt), pinnedBy: p.pinnedBy, message: message(p.message),
    }));
  },
  /** Deletes messages of one channel at once (`MANAGE_MESSAGES`); returns the ids deleted. */
  bulkDelete,
  /** Deletes the `n` most recent messages `filter` keeps (see `purge` in moderation.ts). */
  purge,
  /** One live message (`message.get`, zaun:bot 1.1); `NOT_FOUND` for one the bot may not read. */
  get(channelId: string, messageId: string): Message {
    return message(call(() => w.messages.get(channelId, messageId)));
  },
  /** Uploads a file for the bot's next message (capability `attachments`); returns its id. */
  upload(channelId: string, name: string, mime: string, bytes: Uint8Array): string {
    return call(() => w.messages.upload(channelId, name, mime, bytes));
  },
};

const utf8 = new TextEncoder();
const fromUtf8 = new TextDecoder();

/** The bot's key-value storage (capability `storage_bytes`). */
export const storage = {
  get(key: string): Uint8Array | null {
    return call(() => w.storage.get(key)) ?? null;
  },
  set(key: string, value: Uint8Array): void {
    call(() => w.storage.set(key, value));
  },
  getString(key: string): string | null {
    const v = storage.get(key);
    return v === null ? null : fromUtf8.decode(v);
  },
  setString(key: string, value: string): void {
    storage.set(key, utf8.encode(value));
  },
  /** A JSON value (bigints are not supported by JSON). */
  getJSON<T = unknown>(key: string): T | null {
    const s = storage.getString(key);
    return s === null ? null : (JSON.parse(s) as T);
  },
  setJSON(key: string, value: unknown): void {
    storage.setString(key, JSON.stringify(value));
  },
  delete(key: string): void {
    call(() => w.storage.delete(key));
  },
  /** Adds `by` to the number stored at `key` (a missing key is 0) in one step; the sum (zaun:bot 1.1). */
  increment(key: string, by: number | bigint = 1): bigint {
    return call(() => w.storage.increment(key, BigInt(by)));
  },
  /**
   * Sets `key` to `value` (`null` deletes it) only when its value is `expected` now (`null`:
   * absent). Whether it was set (zaun:bot 1.1).
   */
  compareAndSet(key: string, expected: Uint8Array | null, value: Uint8Array | null): boolean {
    return call(() => w.storage.compareAndSet(key, expected ?? undefined, value ?? undefined));
  },
  /** `set`, expiring `ttlMs` (1 ms to 365 days) from now (zaun:bot 1.1). */
  setExpiring(key: string, value: Uint8Array, ttlMs: number | bigint): void {
    call(() => w.storage.setExpiring(key, value, BigInt(ttlMs)));
  },
  /** Keys starting with `prefix`, in order. */
  keys(prefix = '', options: { after?: string; limit?: number } = {}): string[] {
    return call(() => w.storage.listKeys(prefix, options.after, options.limit ?? 1000));
  },
};

/** Timers (capability `timers`): they fire the bot's `timer` event. */
export const timers = {
  /** Once after `ms`; returns the timer id. */
  after(ms: number, tag: string): number {
    return Number(call(() => w.timers.after(BigInt(ms), tag)));
  },
  /** Every `ms` (≥ 1000). */
  every(ms: number, tag: string): number {
    return Number(call(() => w.timers.every(BigInt(ms), tag)));
  },
  cancel(id: number): void {
    w.timers.cancel(BigInt(id));
  },
};

/** An HTTPS response. */
export interface HttpResponse {
  status: number;
  headers: Record<string, string>;
  body: Uint8Array;
  text(): string;
  json<T = unknown>(): T;
}

export { HttpError };

/**
 * HTTPS to hosts in the bot's `network` grant, and `http://` or `https://` to the exact
 * `host:port` addresses of its `local_network` grant. The host makes the request and checks
 * the URL; the SDK passes it through.
 */
export const http = {
  fetch(url: string, init: { method?: string; headers?: Record<string, string>; body?: string | Uint8Array; timeoutMs?: number } = {}): HttpResponse {
    const body = typeof init.body === 'string' ? utf8.encode(init.body) : init.body;
    const r = httpCall(() => w.http.fetch({
      method: init.method ?? 'GET', url, headers: Object.entries(init.headers ?? {}), body, timeoutMs: init.timeoutMs,
    }));
    const headers = Object.fromEntries(r.headers.map(([k, v]) => [k.toLowerCase(), v]));
    return { status: r.status, headers, body: r.body, text: () => fromUtf8.decode(r.body), json: () => JSON.parse(fromUtf8.decode(r.body)) };
  },
  /** `fetch` without waiting for the body (zaun:bot 1.1); read it with `readStream`. */
  fetchStream,
  /** The next bytes of a stream's body; `null` at its end. */
  readStream,
  /** Closes a stream before its end. */
  closeStream,
};

const levels = ['trace', 'debug', 'info', 'warn', 'error'] as const;
type Level = (typeof levels)[number];

function write(level: Level, args: unknown[]): void {
  const msg = args.map((a) => (typeof a === 'string' ? a : a instanceof Error ? a.stack ?? a.message : JSON.stringify(a, (_, v) => (typeof v === 'bigint' ? v.toString() : v)))).join(' ');
  w.log.write(level, msg);
}

/** Lines for the operator (`zaun-host bot logs`); rate-limited by the host. */
export const log = Object.fromEntries(levels.map((l) => [l, (...args: unknown[]) => write(l, args)])) as Record<Level, (...args: unknown[]) => void>;

/** Reads and moderation, checked by the host against the bot's grants and permissions. */
export const community = {
  getMember: (id: string): Member => member(call(() => w.community.getMember(id))),
  listMembers: (options: { after?: string; limit?: number } = {}): Member[] => call(() => w.community.listMembers(options.after, options.limit ?? 100)).map((m) => member(m)),
  getChannel: (id: string): wit.Channel => call(() => w.community.getChannel(id)),
  listChannels: (): wit.Channel[] => call(() => w.community.listChannels()),
  getRole: (id: string): wit.Role => call(() => w.community.getRole(id)),
  listRoles: (): wit.Role[] => call(() => w.community.listRoles()),
  addRole: (memberId: string, roleId: string): void => call(() => w.community.addRole(memberId, roleId)),
  removeRole: (memberId: string, roleId: string): void => call(() => w.community.removeRole(memberId, roleId)),
  /** Times a member out until `until` (ms); `null` clears it. */
  timeout: (memberId: string, until: number | null, reason?: string): void => call(() => w.community.timeout(memberId, until === null ? undefined : BigInt(until), reason)),
  kick: (memberId: string, reason?: string): void => call(() => w.community.kick(memberId, reason)),
  /** Renames another member (`MANAGE_NICKNAMES`, and above them): 1–32 characters. */
  setDisplayName: (memberId: string, displayName: string): void => call(() => w.community.setDisplayName(memberId, displayName)),
  /** Bans a member (`BAN_MEMBERS`): `{ reason, deleteMessageSeconds }`. */
  ban,
  /** Lifts a ban; a bot cannot lift its own. */
  unban,
  /** Members whose display name starts with `prefix` (capability `members`, zaun:bot 1.1). */
  searchMembers: (prefix: string, limit = 25): Member[] => call(() => w.community.searchMembers(prefix, limit)).map((m) => member(m)),
  /** Members holding `roleId`, in id order (capability `members`, zaun:bot 1.1). */
  membersWithRole: (roleId: string, options: { after?: string; limit?: number } = {}): Member[] => call(() => w.community.membersWithRole(roleId, options.after, options.limit ?? 100)).map((m) => member(m)),
};

/** Replaces the bot's commands at run time (the ones from `bot.command` register at start). */
export function setCommands(commands: CommandLike[]): wit.RegisteredCommand[] {
  return call(() => w.commands.set(commands.map((c) => c.toWit())));
}
