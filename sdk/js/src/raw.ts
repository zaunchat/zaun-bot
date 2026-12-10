/**
 * `@zaun/bot/raw`: the typed wrappers over the host's functions, one object per WIT interface,
 * named as in the WIT (`messages.send`, `roles.create`, `voiceModeration.mute`, …). They take
 * and return plain records and throw `ZaunError` synchronously. The object layer (`Client`) is
 * built on them; reach for these when an object has no method for a call yet.
 *
 * Messages here take `MessagePayload` (`toBody` turns one into the WIT body); the object layer's
 * `MessageCreateOptions` adds `flags`, `allowedMentions` and `files` on top.
 *
 * @packageDocumentation
 */

export { messages, storage, timers, http, log, community, setCommands, HttpError, type HttpResponse, type PinnedMessage } from './api.js';
export { toBody, type MessageOptions, type MessagePayload } from './message.js';
export { ban, unban, bulkDelete, purge, BULK_MAX, BAN_DELETE_SECONDS_MAX, type BanOptions } from './moderation.js';
export { dms } from './dms.js';
export { audit, type AuditQuery } from './audit.js';
export { channels, memberOverride, roleOverride } from './channels.js';
export { presence, Activity, type PresenceStatus } from './presence.js';
export { voice, type LoopMode, type TrackOptions, type VoiceState } from './voice.js';
export { audio, type AudioFormat, type AudioStreamOptions } from './audio.js';
export { roles, type NewRole, type RoleEdit } from './raw/roles.js';
export { voiceModeration } from './raw/voice-moderation.js';
export { automod } from './raw/automod.js';
export { invites } from './raw/invites.js';
export { attachments, reactions, search, type SearchQuery, type SearchPage } from './raw/content.js';
export {
  communitySettings, access, presences, expressions, type CommunityEdit, type ExpressionEdit,
} from './raw/community.js';
export { fetchStream, readStream, closeStream, type HttpStreamHead, type HttpInit } from './raw/http-stream.js';
