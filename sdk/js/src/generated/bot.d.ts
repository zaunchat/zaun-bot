/// <reference path="./interfaces/zaun-bot-audio.d.ts" />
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
declare module 'zaun:bot/bot@0.3.0' {
  export type Event = import('zaun:bot/types@0.3.0').Event;
  export type Interaction = import('zaun:bot/types@0.3.0').Interaction;
  export type Choice = import('zaun:bot/types@0.3.0').Choice;
  export type Registration = import('zaun:bot/types@0.3.0').Registration;
  export type VoiceEvent = import('zaun:bot/voice@0.3.0').VoiceEvent;
  export type * as ZaunBotAudio030 from 'zaun:bot/audio@0.3.0'; // import zaun:bot/audio@0.3.0
  export type * as ZaunBotCommands030 from 'zaun:bot/commands@0.3.0'; // import zaun:bot/commands@0.3.0
  export type * as ZaunBotCommunity030 from 'zaun:bot/community@0.3.0'; // import zaun:bot/community@0.3.0
  export type * as ZaunBotDms030 from 'zaun:bot/dms@0.3.0'; // import zaun:bot/dms@0.3.0
  export type * as ZaunBotHttp030 from 'zaun:bot/http@0.3.0'; // import zaun:bot/http@0.3.0
  export type * as ZaunBotInteractions030 from 'zaun:bot/interactions@0.3.0'; // import zaun:bot/interactions@0.3.0
  export type * as ZaunBotLog030 from 'zaun:bot/log@0.3.0'; // import zaun:bot/log@0.3.0
  export type * as ZaunBotMessages030 from 'zaun:bot/messages@0.3.0'; // import zaun:bot/messages@0.3.0
  export type * as ZaunBotPresence030 from 'zaun:bot/presence@0.3.0'; // import zaun:bot/presence@0.3.0
  export type * as ZaunBotStorage030 from 'zaun:bot/storage@0.3.0'; // import zaun:bot/storage@0.3.0
  export type * as ZaunBotTimers030 from 'zaun:bot/timers@0.3.0'; // import zaun:bot/timers@0.3.0
  export type * as ZaunBotTypes030 from 'zaun:bot/types@0.3.0'; // import zaun:bot/types@0.3.0
  export type * as ZaunBotVoice030 from 'zaun:bot/voice@0.3.0'; // import zaun:bot/voice@0.3.0
  /**
  * Called once per instance start with the bot's configuration: the keys its manifest
  * declares in `[config]`, each with the owner's value or else the declared default (keys
  * with neither are left out). Secret values are passed like any other.
  */
  export function init(config: Array<[string, string]>): Registration;
  /**
  * The owner changed the configuration while the bot runs: every value again, as for
  * `init`. The instance is not restarted and its commands stay registered.
  */
  export function onConfigChange(config: Array<[string, string]>): void;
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
