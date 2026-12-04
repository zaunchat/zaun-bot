/// <reference path="./generated/bot.d.ts" />
/// <reference path="./globals.d.ts" />
/**
 * The low-level `zaun:bot` world: the only module that imports the host's functions. Everything
 * else in the SDK goes through it, so tests can swap the `zaun:bot/*` modules for mocks.
 *
 * @module
 */

import * as commands from 'zaun:bot/commands@0.1.0';
import * as community from 'zaun:bot/community@0.1.0';
import * as dms from 'zaun:bot/dms@0.1.0';
import * as http from 'zaun:bot/http@0.1.0';
import * as interactions from 'zaun:bot/interactions@0.1.0';
import * as log from 'zaun:bot/log@0.1.0';
import * as messages from 'zaun:bot/messages@0.1.0';
import * as presence from 'zaun:bot/presence@0.1.0';
import * as storage from 'zaun:bot/storage@0.1.0';
import * as timers from 'zaun:bot/timers@0.1.0';
import * as voice from 'zaun:bot/voice@0.1.0';

export { commands, community, dms, http, interactions, log, messages, presence, storage, timers, voice };

/** WIT types of the `zaun:bot/types` interface, as jco maps them to JavaScript. */
export type * as wit from 'zaun:bot/types@0.1.0';
/** WIT types of the `zaun:bot/voice` interface. */
export type * as voiceTypes from 'zaun:bot/voice@0.1.0';
/** WIT types of the `zaun:bot/http` interface. */
export type * as httpTypes from 'zaun:bot/http@0.1.0';
