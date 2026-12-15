/// <reference path="./interfaces/zaun-bot-access.d.ts" />
/// <reference path="./interfaces/zaun-bot-attachments.d.ts" />
/// <reference path="./interfaces/zaun-bot-audio.d.ts" />
/// <reference path="./interfaces/zaun-bot-audit.d.ts" />
/// <reference path="./interfaces/zaun-bot-automod.d.ts" />
/// <reference path="./interfaces/zaun-bot-channels.d.ts" />
/// <reference path="./interfaces/zaun-bot-commands.d.ts" />
/// <reference path="./interfaces/zaun-bot-community-settings.d.ts" />
/// <reference path="./interfaces/zaun-bot-community.d.ts" />
/// <reference path="./interfaces/zaun-bot-dms.d.ts" />
/// <reference path="./interfaces/zaun-bot-event-members.d.ts" />
/// <reference path="./interfaces/zaun-bot-expressions.d.ts" />
/// <reference path="./interfaces/zaun-bot-http.d.ts" />
/// <reference path="./interfaces/zaun-bot-interactions.d.ts" />
/// <reference path="./interfaces/zaun-bot-invites.d.ts" />
/// <reference path="./interfaces/zaun-bot-log.d.ts" />
/// <reference path="./interfaces/zaun-bot-messages.d.ts" />
/// <reference path="./interfaces/zaun-bot-presence.d.ts" />
/// <reference path="./interfaces/zaun-bot-presences.d.ts" />
/// <reference path="./interfaces/zaun-bot-reactions.d.ts" />
/// <reference path="./interfaces/zaun-bot-roles.d.ts" />
/// <reference path="./interfaces/zaun-bot-search.d.ts" />
/// <reference path="./interfaces/zaun-bot-storage.d.ts" />
/// <reference path="./interfaces/zaun-bot-timers.d.ts" />
/// <reference path="./interfaces/zaun-bot-types.d.ts" />
/// <reference path="./interfaces/zaun-bot-voice-moderation.d.ts" />
/// <reference path="./interfaces/zaun-bot-voice.d.ts" />
declare module 'zaun:bot/bot-sdk@1.3.0' {
  export type Event = import('zaun:bot/types@1.3.0').Event;
  export type Interaction = import('zaun:bot/types@1.3.0').Interaction;
  export type Choice = import('zaun:bot/types@1.3.0').Choice;
  export type Registration = import('zaun:bot/types@1.3.0').Registration;
  export type ReviewItem = import('zaun:bot/types@1.3.0').ReviewItem;
  export type Verdict = import('zaun:bot/types@1.3.0').Verdict;
  export type VoiceEvent = import('zaun:bot/voice@1.3.0').VoiceEvent;
  export type * as ZaunBotAccess130 from 'zaun:bot/access@1.3.0'; // import zaun:bot/access@1.3.0
  export type * as ZaunBotAttachments130 from 'zaun:bot/attachments@1.3.0'; // import zaun:bot/attachments@1.3.0
  export type * as ZaunBotAudio130 from 'zaun:bot/audio@1.3.0'; // import zaun:bot/audio@1.3.0
  export type * as ZaunBotAudit130 from 'zaun:bot/audit@1.3.0'; // import zaun:bot/audit@1.3.0
  export type * as ZaunBotAutomod130 from 'zaun:bot/automod@1.3.0'; // import zaun:bot/automod@1.3.0
  export type * as ZaunBotChannels130 from 'zaun:bot/channels@1.3.0'; // import zaun:bot/channels@1.3.0
  export type * as ZaunBotCommands130 from 'zaun:bot/commands@1.3.0'; // import zaun:bot/commands@1.3.0
  export type * as ZaunBotCommunitySettings130 from 'zaun:bot/community-settings@1.3.0'; // import zaun:bot/community-settings@1.3.0
  export type * as ZaunBotCommunity130 from 'zaun:bot/community@1.3.0'; // import zaun:bot/community@1.3.0
  export type * as ZaunBotDms130 from 'zaun:bot/dms@1.3.0'; // import zaun:bot/dms@1.3.0
  export type * as ZaunBotExpressions130 from 'zaun:bot/expressions@1.3.0'; // import zaun:bot/expressions@1.3.0
  export type * as ZaunBotHttp130 from 'zaun:bot/http@1.3.0'; // import zaun:bot/http@1.3.0
  export type * as ZaunBotInteractions130 from 'zaun:bot/interactions@1.3.0'; // import zaun:bot/interactions@1.3.0
  export type * as ZaunBotInvites130 from 'zaun:bot/invites@1.3.0'; // import zaun:bot/invites@1.3.0
  export type * as ZaunBotLog130 from 'zaun:bot/log@1.3.0'; // import zaun:bot/log@1.3.0
  export type * as ZaunBotMessages130 from 'zaun:bot/messages@1.3.0'; // import zaun:bot/messages@1.3.0
  export type * as ZaunBotPresence130 from 'zaun:bot/presence@1.3.0'; // import zaun:bot/presence@1.3.0
  export type * as ZaunBotPresences130 from 'zaun:bot/presences@1.3.0'; // import zaun:bot/presences@1.3.0
  export type * as ZaunBotReactions130 from 'zaun:bot/reactions@1.3.0'; // import zaun:bot/reactions@1.3.0
  export type * as ZaunBotRoles130 from 'zaun:bot/roles@1.3.0'; // import zaun:bot/roles@1.3.0
  export type * as ZaunBotSearch130 from 'zaun:bot/search@1.3.0'; // import zaun:bot/search@1.3.0
  export type * as ZaunBotStorage130 from 'zaun:bot/storage@1.3.0'; // import zaun:bot/storage@1.3.0
  export type * as ZaunBotTimers130 from 'zaun:bot/timers@1.3.0'; // import zaun:bot/timers@1.3.0
  export type * as ZaunBotTypes130 from 'zaun:bot/types@1.3.0'; // import zaun:bot/types@1.3.0
  export type * as ZaunBotVoiceModeration130 from 'zaun:bot/voice-moderation@1.3.0'; // import zaun:bot/voice-moderation@1.3.0
  export type * as ZaunBotVoice130 from 'zaun:bot/voice@1.3.0'; // import zaun:bot/voice@1.3.0
  export * as eventMembers from 'zaun:bot/event-members@1.3.0'; // export zaun:bot/event-members@1.3.0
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
  /**
  * A member's post or edit, held until this bot (and every other review bot, in install
  * order) decides. Called only for a bot granted the `review` capability, for messages
  * in channels it can view; not for bots' messages, direct messages or end-to-end
  * encrypted channels (the host cannot read those posts). Answer quickly:
  * the sender waits, and a bot that runs past the host's review timeout (3 s by
  * default) is skipped or blocks, as the community's `review_failure` says. Bots built
  * without this export (0.1.0-0.3.0) cannot hold `review`.
  */
  export function onReview(item: ReviewItem): Verdict;
}
