/// <reference path="./interfaces/zaun-bot-commands.d.ts" />
/// <reference path="./interfaces/zaun-bot-community.d.ts" />
/// <reference path="./interfaces/zaun-bot-dms.d.ts" />
/// <reference path="./interfaces/zaun-bot-http.d.ts" />
/// <reference path="./interfaces/zaun-bot-interactions.d.ts" />
/// <reference path="./interfaces/zaun-bot-log.d.ts" />
/// <reference path="./interfaces/zaun-bot-messages.d.ts" />
/// <reference path="./interfaces/zaun-bot-presence.d.ts" />
/// <reference path="./interfaces/zaun-bot-storage.d.ts" />
/// <reference path="./interfaces/zaun-bot-timers.d.ts" />
/// <reference path="./interfaces/zaun-bot-types.d.ts" />
/// <reference path="./interfaces/zaun-bot-voice.d.ts" />
declare module 'zaun:bot/bot@0.1.0' {
  export type Event = import('zaun:bot/types@0.1.0').Event;
  export type Interaction = import('zaun:bot/types@0.1.0').Interaction;
  export type Choice = import('zaun:bot/types@0.1.0').Choice;
  export type Registration = import('zaun:bot/types@0.1.0').Registration;
  export type VoiceEvent = import('zaun:bot/voice@0.1.0').VoiceEvent;
  export type * as ZaunBotCommands010 from 'zaun:bot/commands@0.1.0'; // import zaun:bot/commands@0.1.0
  export type * as ZaunBotCommunity010 from 'zaun:bot/community@0.1.0'; // import zaun:bot/community@0.1.0
  export type * as ZaunBotDms010 from 'zaun:bot/dms@0.1.0'; // import zaun:bot/dms@0.1.0
  export type * as ZaunBotHttp010 from 'zaun:bot/http@0.1.0'; // import zaun:bot/http@0.1.0
  export type * as ZaunBotInteractions010 from 'zaun:bot/interactions@0.1.0'; // import zaun:bot/interactions@0.1.0
  export type * as ZaunBotLog010 from 'zaun:bot/log@0.1.0'; // import zaun:bot/log@0.1.0
  export type * as ZaunBotMessages010 from 'zaun:bot/messages@0.1.0'; // import zaun:bot/messages@0.1.0
  export type * as ZaunBotPresence010 from 'zaun:bot/presence@0.1.0'; // import zaun:bot/presence@0.1.0
  export type * as ZaunBotStorage010 from 'zaun:bot/storage@0.1.0'; // import zaun:bot/storage@0.1.0
  export type * as ZaunBotTimers010 from 'zaun:bot/timers@0.1.0'; // import zaun:bot/timers@0.1.0
  export type * as ZaunBotTypes010 from 'zaun:bot/types@0.1.0'; // import zaun:bot/types@0.1.0
  export type * as ZaunBotVoice010 from 'zaun:bot/voice@0.1.0'; // import zaun:bot/voice@0.1.0
  /**
  * Called once per instance start with the operator's per-bot configuration.
  */
  export function init(config: Array<[string, string]>): Registration;
  /**
  * A subscribed event (§9.2).
  */
  export function onEvent(event: Event): void;
  /**
  * An application command, component click or modal submit.
  */
  export function onInteraction(interaction: Interaction): void;
  /**
  * Autocomplete: return up to 25 choices for the focused option.
  */
  export function onAutocomplete(interaction: Interaction): Array<Choice>;
  /**
  * A timer fired.
  */
  export function onTimer(id: bigint, tag: string): void;
  /**
  * Something happened in the bot's voice stay or player.
  */
  export function onVoiceEvent(event: VoiceEvent): void;
}
