/// <reference path="./generated/bot-sdk.d.ts" />
/// <reference path="./globals.d.ts" />
/**
 * The low-level `zaun:bot` world: the only module that imports the host's functions. Everything
 * else in the SDK goes through it, so tests can swap the `zaun:bot/*` modules for mocks.
 *
 * @module
 */

import * as audio from 'zaun:bot/audio@1.2.0';
import * as audit from 'zaun:bot/audit@1.2.0';
import * as channels from 'zaun:bot/channels@1.2.0';
import * as commands from 'zaun:bot/commands@1.2.0';
import * as community from 'zaun:bot/community@1.2.0';
import * as dms from 'zaun:bot/dms@1.2.0';
import * as http from 'zaun:bot/http@1.2.0';
import * as interactions from 'zaun:bot/interactions@1.2.0';
import * as log from 'zaun:bot/log@1.2.0';
import * as messages from 'zaun:bot/messages@1.2.0';
import * as presence from 'zaun:bot/presence@1.2.0';
import * as storage from 'zaun:bot/storage@1.2.0';
import * as timers from 'zaun:bot/timers@1.2.0';
import * as voice from 'zaun:bot/voice@1.2.0';
// zaun:bot 1.1.0
import * as access from 'zaun:bot/access@1.2.0';
import * as attachments from 'zaun:bot/attachments@1.2.0';
import * as automod from 'zaun:bot/automod@1.2.0';
import * as communitySettings from 'zaun:bot/community-settings@1.2.0';
import * as expressions from 'zaun:bot/expressions@1.2.0';
import * as invites from 'zaun:bot/invites@1.2.0';
import * as presences from 'zaun:bot/presences@1.2.0';
import * as reactions from 'zaun:bot/reactions@1.2.0';
import * as roles from 'zaun:bot/roles@1.2.0';
import * as search from 'zaun:bot/search@1.2.0';
import * as voiceModeration from 'zaun:bot/voice-moderation@1.2.0';

export { audio, audit, channels, commands, community, dms, http, interactions, log, messages, presence, storage, timers, voice };
export {
  access, attachments, automod, communitySettings, expressions, invites, presences, reactions, roles, search, voiceModeration,
};

/** WIT types of the `zaun:bot/types` interface, as jco maps them to JavaScript. */
export type * as wit from 'zaun:bot/types@1.2.0';
/** WIT types of the `zaun:bot/voice` interface. */
export type * as voiceTypes from 'zaun:bot/voice@1.2.0';
/** WIT types of the `zaun:bot/audio` interface. */
export type * as audioTypes from 'zaun:bot/audio@1.2.0';
/** WIT types of the `zaun:bot/http` interface. */
export type * as httpTypes from 'zaun:bot/http@1.2.0';
/** WIT types of the `zaun:bot/roles` interface (1.1). */
export type * as rolesTypes from 'zaun:bot/roles@1.2.0';
/** WIT types of the `zaun:bot/automod` interface (1.1). */
export type * as automodTypes from 'zaun:bot/automod@1.2.0';
/** WIT types of the `zaun:bot/invites` interface (1.1). */
export type * as invitesTypes from 'zaun:bot/invites@1.2.0';
/** WIT types of the `zaun:bot/search` interface (1.1). */
export type * as searchTypes from 'zaun:bot/search@1.2.0';
/** WIT types of the `zaun:bot/community-settings` interface (1.1). */
export type * as communitySettingsTypes from 'zaun:bot/community-settings@1.2.0';
/** WIT types of the `zaun:bot/expressions` interface (1.1). */
export type * as expressionsTypes from 'zaun:bot/expressions@1.2.0';
/** WIT types of the `zaun:bot/audit` interface (`AuditQuery`, 1.1). */
export type * as auditTypes from 'zaun:bot/audit@1.2.0';
