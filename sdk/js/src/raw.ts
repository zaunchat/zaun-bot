/**
 * `@zaun/bot/raw`: the typed wrappers over the host's functions, one object per WIT interface,
 * named as in the WIT (`messages.send`, `roles.create`, `voiceModeration.mute`, …). They take
 * and return plain records and throw `ZaunError` synchronously. The object layer (`Client`) is
 * built on them; reach for these when an object has no method for a call yet.
 *
 * Also exported from `@zaun/bot` as the namespace `raw` (`raw.roles.create(..)`).
 *
 * @packageDocumentation
 */

export { messages, storage, timers, http, log, community, setCommands, type HttpResponse, type PinnedMessage } from './api.js';
export { dms } from './dms.js';
export { audit, type AuditQuery } from './audit.js';
export { channels, memberOverride, roleOverride } from './channels.js';
export { presence } from './presence.js';
export { voice } from './voice.js';
export { audio } from './audio.js';
export { roles, type NewRole, type RoleEdit } from './raw/roles.js';
export { voiceModeration } from './raw/voice-moderation.js';
export { automod } from './raw/automod.js';
export { invites } from './raw/invites.js';
export { attachments, reactions, search, type SearchQuery, type SearchPage } from './raw/content.js';
export {
  communitySettings, access, presences, expressions, type CommunityEdit, type ExpressionEdit,
} from './raw/community.js';
export { fetchStream, readStream, closeStream, type HttpStreamHead, type HttpInit } from './raw/http-stream.js';
