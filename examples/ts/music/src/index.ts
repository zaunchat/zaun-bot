// A music bot: `/play` a song by name (through the media server beside the host) or an Ogg Opus
// URL, joining the caller's voice channel when the bot is in none; `/join`, `/queue`, `/skip`,
// `/pause`, `/resume`, `/stop`, `/leave`; queue control (`/remove`, `/move`, `/shuffle`, `/clear`,
// `/loop`; queue.ts); `/nowplaying` with a progress bar, `/seek` and `/volume` (player.ts); `/tone`,
// the low-level audio API (tone.ts); and buttons on the now-playing message. It leaves when
// everyone else has left.
//
// The host fetches and plays the audio in real time; the bot only says what to play. The media
// server's address is the `media_server` setting (`[config]` in `zaun-bot.toml`); without one, or
// when the host refuses `local_network`, `/play` takes direct URLs only.
import { Activity, SlashCommandBuilder, ZaunError, type Interaction } from '@zaun/bot/classic';
import { act, bot, controls, queueText, simple } from './bot.js';
import { resolve, type Found } from './media.js';
import './player.js';
import './queue.js';
import './tone.js';

bot.command(
  new SlashCommandBuilder().setName('join').setDescription('Join a voice channel')
    .addChannelOption((o) => o.setName('channel').setDescription('A voice channel').setRequired(true)),
  (i) => {
    if (!i.isChatInputCommand()) return;
    const channel = i.options.getChannel('channel', true);
    try {
      bot.voice.join(channel?.channelId ?? '');
      i.reply({ content: 'Joined. 🎶', components: [controls()] });
    } catch (e) {
      i.reply({ content: `Could not join: ${e instanceof ZaunError ? e.code : String(e)}`, ephemeral: true });
    }
  },
);

/**
 * Joins the caller's voice channel when the bot is in none. Hosts before WIT 0.2.0 do not say
 * where the caller is: then the bot asks for `/join`, as it always did.
 */
function joinCaller(i: Interaction): void {
  if (bot.voice.state().channel) return;
  const channel = i.member.voiceChannelId;
  if (!channel) throw new Error('join a voice channel first (or use /join)');
  bot.voice.join(channel);
}

/** A URL as is, or a search through the media server. */
function find(song: string, title: string | null): Found {
  if (/^https?:\/\//.test(song)) return { url: song, title: title ?? song };
  const server = bot.config.get('media_server');
  if (!server) throw new Error('no media server is set up: give an Ogg Opus URL instead');
  const found = resolve(server, song);
  return { url: found.url, title: title ?? found.title };
}

bot.command(
  new SlashCommandBuilder().setName('play').setDescription('Play now, or queue if something is playing')
    .addStringOption((o) => o.setName('song').setDescription('A song to search for, or an audio URL').setRequired(true).setMinLength(1).setMaxLength(500))
    .addStringOption((o) => o.setName('title').setDescription('What to call it').setMinLength(1).setMaxLength(80)),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    let track: Found;
    try {
      joinCaller(i);
      track = find(i.options.getString('song', true) ?? '', i.options.getString('title'));
    } catch (e) {
      return `Could not play: ${e instanceof Error ? e.message : String(e)}.`;
    }
    if (bot.voice.state().status === 'idle') {
      bot.voice.play(track);
      return `Playing **${track.title}**`;
    }
    return `Queued **${track.title}** (#${bot.voice.enqueue(track)})`;
  }),
);

simple('queue', 'What is playing and what comes next', queueText);
simple('skip', 'Skip the current track', () => (bot.voice.skip(), 'Skipped.'));
simple('pause', 'Pause', () => (bot.voice.pause(), 'Paused.'));
simple('resume', 'Resume', () => (bot.voice.resume(), 'Resumed.'));
simple('stop', 'Stop and clear the queue', () => (bot.voice.stop(), 'Stopped.'));
simple('leave', 'Leave the voice channel', () => (bot.voice.leave(), 'Bye! 👋'));

bot.component('music:', (i) => act(i, () => {
  switch (i.customId) {
    case 'music:pause': bot.voice.pause(); return 'Paused.';
    case 'music:resume': bot.voice.resume(); return 'Resumed.';
    case 'music:skip': bot.voice.skip(); return 'Skipped.';
    default: bot.voice.stop(); return 'Stopped.';
  }
}));

// Members see "Listening to <track>" next to the bot while it plays.
bot.on('trackStart', (title) => bot.presence.set('online', Activity.listening(title ?? 'music')));
bot.on('trackEnd', () => bot.presence.set('online'));
bot.on('trackError', (error) => bot.log.warn(`track failed: ${error}`));
// Everyone else left: stop playing to an empty room.
bot.on('voiceMemberLeave', () => {
  if (bot.voice.state().participants.length === 0) bot.voice.leave();
});
bot.on('voiceEnd', (reason) => {
  bot.presence.set('online');
  bot.log.info(`voice stay ended: ${reason ?? 'left'}`);
});

// The owner changed a setting: `bot.config` already holds the new values.
bot.on('config', (config) => bot.log.info(`media server: ${config.get('media_server') ?? 'none'}`));

export const { init, onConfigChange, onEvent, onInteraction, onAutocomplete, onTimer, onVoiceEvent, onReview } = bot.exports();
