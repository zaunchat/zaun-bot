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
declare module 'zaun:bot/bot@0.2.0' {
  export type Event = import('zaun:bot/types@0.2.0').Event;
  export type Interaction = import('zaun:bot/types@0.2.0').Interaction;
  export type Choice = import('zaun:bot/types@0.2.0').Choice;
  export type Registration = import('zaun:bot/types@0.2.0').Registration;
  export type VoiceEvent = import('zaun:bot/voice@0.2.0').VoiceEvent;
  export type * as ZaunBotAudio020 from 'zaun:bot/audio@0.2.0'; // import zaun:bot/audio@0.2.0
  export type * as ZaunBotCommands020 from 'zaun:bot/commands@0.2.0'; // import zaun:bot/commands@0.2.0
  export type * as ZaunBotCommunity020 from 'zaun:bot/community@0.2.0'; // import zaun:bot/community@0.2.0
  export type * as ZaunBotDms020 from 'zaun:bot/dms@0.2.0'; // import zaun:bot/dms@0.2.0
  export type * as ZaunBotHttp020 from 'zaun:bot/http@0.2.0'; // import zaun:bot/http@0.2.0
  export type * as ZaunBotInteractions020 from 'zaun:bot/interactions@0.2.0'; // import zaun:bot/interactions@0.2.0
  export type * as ZaunBotLog020 from 'zaun:bot/log@0.2.0'; // import zaun:bot/log@0.2.0
  export type * as ZaunBotMessages020 from 'zaun:bot/messages@0.2.0'; // import zaun:bot/messages@0.2.0
  export type * as ZaunBotPresence020 from 'zaun:bot/presence@0.2.0'; // import zaun:bot/presence@0.2.0
  export type * as ZaunBotStorage020 from 'zaun:bot/storage@0.2.0'; // import zaun:bot/storage@0.2.0
  export type * as ZaunBotTimers020 from 'zaun:bot/timers@0.2.0'; // import zaun:bot/timers@0.2.0
  export type * as ZaunBotTypes020 from 'zaun:bot/types@0.2.0'; // import zaun:bot/types@0.2.0
  export type * as ZaunBotVoice020 from 'zaun:bot/voice@0.2.0'; // import zaun:bot/voice@0.2.0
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
