/**
 * Zaun permission bits (permissions.md §1.1, `zaun-community-protocol`'s table), named like
 * discord.js's `PermissionFlagsBits`, and {@link Permissions}: a set of them.
 */

import type * as wit from 'zaun:bot/types@0.6.0';

/** Every assigned bit, by name. Positions are the protocol's, frozen forever. */
export const PermissionFlagsBits = {
  ViewChannel: 1n << 0n,
  ManageChannels: 1n << 1n,
  ManageRoles: 1n << 2n,
  ManageCommunity: 1n << 3n,
  ViewAuditLog: 1n << 4n,
  CreateInvite: 1n << 5n,
  ManageInvites: 1n << 6n,
  KickMembers: 1n << 7n,
  BanMembers: 1n << 8n,
  TimeoutMembers: 1n << 9n,
  ManageWebhooks: 1n << 10n,
  ManageEmojis: 1n << 11n,
  Administrator: 1n << 12n,
  ChangeNickname: 1n << 13n,
  ManageNicknames: 1n << 14n,
  ApproveMembers: 1n << 15n,
  SendMessages: 1n << 16n,
  ReadMessageHistory: 1n << 17n,
  ManageMessages: 1n << 18n,
  AttachFiles: 1n << 19n,
  EmbedLinks: 1n << 20n,
  AddReactions: 1n << 21n,
  MentionEveryone: 1n << 22n,
  CreateThreads: 1n << 23n,
  ManageThreads: 1n << 24n,
  SendMessagesInThreads: 1n << 25n,
  BypassSlowmode: 1n << 26n,
  UseApplicationCommands: 1n << 27n,
  /** Keep files permanently (granted only by the owner or administrators). */
  KeepFiles: 1n << 28n,
  /** Pin and unpin messages. */
  PinMessages: 1n << 29n,
  /** Manage the community's bots (granted only by the owner; administrators lack it). */
  ManageBots: 1n << 30n,
  Connect: 1n << 32n,
  Speak: 1n << 33n,
  Stream: 1n << 34n,
  Video: 1n << 35n,
  MuteMembers: 1n << 36n,
  DeafenMembers: 1n << 37n,
  MoveMembers: 1n << 38n,
  ManageReports: 1n << 48n,
  ManageSafety: 1n << 49n,
} as const;

/** A permission's name in {@link PermissionFlagsBits}. */
export type PermissionName = keyof typeof PermissionFlagsBits;

/** Whether `bits` holds every bit of `needed`. */
export function hasPermission(bits: bigint, needed: bigint): boolean {
  return (bits & needed) === needed;
}

/** The `@everyone` role's id (16 zero bytes); every member holds it. */
export const EVERYONE_ROLE_ID = 'AAAAAAAAAAAAAAAAAAAAAA';

const ENTRIES = Object.entries(PermissionFlagsBits) as [PermissionName, bigint][];
const KNOWN = ENTRIES.reduce((all, [, bit]) => all | bit, 0n);

/** `ManageMessages` → `MANAGE_MESSAGES` (the protocol's and the manifest's spelling). */
function protocolName(name: string): string {
  return name.replace(/([a-z])([A-Z])/g, '$1_$2').toUpperCase();
}

function squash(s: string): string {
  return s.replace(/[\s_-]/g, '').toUpperCase();
}

/** Anything a {@link Permissions} can be made from. */
export type PermissionsResolvable = Permissions | bigint | number | string | PermissionName | readonly PermissionsResolvable[];

/**
 * A set of permission bits (discord.js's `PermissionsBitField`). Unknown bits from a newer host
 * are kept, never dropped.
 *
 * ```ts
 * const mod = new Permissions(['ManageMessages', 'TimeoutMembers']);
 * mod.has('ManageMessages');                    // true
 * mod.missing(PermissionFlagsBits.BanMembers);  // ['BanMembers']
 * String(mod);                                  // 'TIMEOUT_MEMBERS | MANAGE_MESSAGES'
 * Permissions.parse('262144').toArray();        // ['ManageMessages']
 * ```
 */
export class Permissions {
  /** The flags by name. */
  static readonly Flags = PermissionFlagsBits;
  /** Every assigned bit. */
  static readonly All = KNOWN;
  /** Bits only the owner may grant, and that `Administrator` does not imply. */
  static readonly OwnerGranted = PermissionFlagsBits.ManageBots;

  /** The raw bits. */
  readonly bitfield: bigint;

  constructor(bits: PermissionsResolvable = 0n) {
    this.bitfield = Permissions.resolve(bits);
  }

  /**
   * The bits of `p`: a bigint, a safe-integer number, a decimal or `0x` string (the wire's
   * form), a name (`'ManageMessages'`, `'MANAGE_MESSAGES'`, `'manage messages'`), names joined
   * by `|`, `,` or `+`, or a list of any of these. Throws on an unknown name.
   */
  static resolve(p: PermissionsResolvable): bigint {
    if (p instanceof Permissions) return p.bitfield;
    if (typeof p === 'bigint') return p;
    if (typeof p === 'number') return BigInt(p);
    if (Array.isArray(p)) return p.reduce<bigint>((all, x) => all | Permissions.resolve(x as PermissionsResolvable), 0n);
    return (p as string).split(/[|,+]/).map((s) => s.trim()).filter((s) => s && s.toUpperCase() !== 'NONE')
      .reduce((all, part) => all | Permissions.one(part), 0n);
  }

  private static one(part: string): bigint {
    if (/^\d+$/.test(part) || /^0x[0-9a-f]+$/i.test(part)) return BigInt(part);
    const hit = ENTRIES.find(([name]) => squash(name) === squash(part));
    if (!hit) throw new RangeError(`unknown permission \`${part}\``);
    return hit[1];
  }

  /** Parses the text forms {@link resolve} takes. */
  static parse(text: string): Permissions {
    return new Permissions(text);
  }

  /**
   * What `roleIds` grant at community level, from the community's `roles`: `@everyone`'s bits,
   * each held role's, and every bit but `ManageBots` for an `Administrator`. An estimate for
   * showing or pre-checking only: a bot cannot see the owner (who holds every permission), channel
   * overrides, timeouts or lockdowns, and the host checks every command. To keep a command from
   * members without a permission, use `setDefaultMemberPermissions` (the host enforces it).
   */
  static fromRoles(roleIds: readonly string[], roles: readonly wit.Role[]): Permissions {
    const p = roles.filter((r) => r.roleId === EVERYONE_ROLE_ID || roleIds.includes(r.roleId))
      .reduce((all, r) => all | r.permissions, 0n);
    if (p & PermissionFlagsBits.Administrator) {
      return new Permissions((KNOWN & ~Permissions.OwnerGranted) | (p & Permissions.OwnerGranted));
    }
    return new Permissions(p & KNOWN);
  }

  /** Whether every bit of `p` is set. */
  has(p: PermissionsResolvable): boolean {
    return hasPermission(this.bitfield, Permissions.resolve(p));
  }

  /** Whether at least one bit of `p` is set. */
  any(p: PermissionsResolvable): boolean {
    return (this.bitfield & Permissions.resolve(p)) !== 0n;
  }

  /** The names of the bits of `p` this set lacks. */
  missing(p: PermissionsResolvable): PermissionName[] {
    return new Permissions(Permissions.resolve(p) & ~this.bitfield).toArray();
  }

  /** A new set with the bits of `p` added. */
  add(p: PermissionsResolvable): Permissions {
    return new Permissions(this.bitfield | Permissions.resolve(p));
  }

  /** A new set with the bits of `p` removed. */
  remove(p: PermissionsResolvable): Permissions {
    return new Permissions(this.bitfield & ~Permissions.resolve(p));
  }

  /** The names of the known bits set, lowest first. */
  toArray(): PermissionName[] {
    return ENTRIES.filter(([, bit]) => this.bitfield & bit).map(([name]) => name);
  }

  /** The bits set that this SDK has no name for. */
  unknown(): bigint {
    return this.bitfield & ~KNOWN;
  }

  /** Plain words for messages to members: `'Ban Members, Manage Messages'`. */
  describe(): string {
    return this.toArray().map((n) => n.replace(/([a-z])([A-Z])/g, '$1 $2')).join(', ');
  }

  /** The protocol names joined by ` | ` (unknown bits as hex), or `NONE`. */
  toString(): string {
    const parts: string[] = this.toArray().map(protocolName);
    if (this.unknown()) parts.push(`0x${this.unknown().toString(16)}`);
    return parts.length ? parts.join(' | ') : 'NONE';
  }

  /** The wire's form: a decimal string. */
  toJSON(): string {
    return this.bitfield.toString();
  }

  /** The protocol names (`MANAGE_MESSAGES`), as a manifest's `permissions` lists them. */
  toProtocolNames(): string[] {
    return this.toArray().map(protocolName);
  }
}
