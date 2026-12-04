// `/nowplaying` with a progress bar, `/seek` and `/volume`. Hosts that cannot seek (or a live
// stream) or change the volume (no Opus encoder yet) answer `UNSUPPORTED`; the bot says so.
import { SlashCommandBuilder } from '@zaun/bot';
import { act, bot, controls } from './bot.js';

/** `m:ss`, or `h:mm:ss` from an hour on. */
export function clock(ms: number): string {
  const s = Math.floor(ms / 1000);
  const two = (n: number) => String(n).padStart(2, '0');
  return s >= 3600 ? `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`;
}

/** `1:30`, `90` or `1:02:03` as ms; `null` when it is none of those. */
function parseClock(text: string): number | null {
  const parts = text.trim().split(':');
  if (!parts.every((p) => /^\d+$/.test(p))) return null;
  return parts.reduce((acc, p) => acc * 60 + Number(p), 0) * 1000;
}

/** `▬▬▬▬🔘▬▬▬▬▬▬ 1:23 / 3:45`, or `🔴 live · 1:23` without a length. */
export function progressBar(positionMs: number, durationMs: number | undefined): string {
  const width = 14;
  if (!durationMs) return `🔴 live · ${clock(positionMs)}`;
  const at = Math.min(Math.floor((Math.min(positionMs, durationMs) * width) / durationMs), width - 1);
  const bar = Array.from({ length: width }, (_, i) => (i === at ? '🔘' : '▬')).join('');
  return `${bar} ${clock(positionMs)} / ${clock(durationMs)}`;
}

bot.command(new SlashCommandBuilder().setName('nowplaying').setDescription('What is playing, and how far along'), (i) => {
  const s = bot.voice.state();
  if (s.status === 'idle' || !s.current) return i.reply({ content: 'Nothing is playing.', ephemeral: true });
  const paused = s.status === 'paused' ? ' (paused)' : '';
  return i.reply({ content: `🎶 **${s.current}**${paused}\n${progressBar(s.positionMs, s.durationMs)}`, components: [controls()] });
});

bot.command(
  new SlashCommandBuilder().setName('seek').setDescription('Jump within the current track')
    .addStringOption((o) => o.setName('to').setDescription('Where to jump: 1:30, or seconds').setRequired(true).setMinLength(1).setMaxLength(8)),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    const ms = parseClock(i.options.getString('to', true));
    if (ms === null) return 'Write the time as 1:30 or as seconds.';
    bot.voice.seek(ms);
    return `Jumped to ${clock(ms)}.`;
  }, 'seek in this track (live streams never can)'),
);

bot.command(
  new SlashCommandBuilder().setName('volume').setDescription('Set the volume')
    .addIntegerOption((o) => o.setName('percent').setDescription('0 to 200; 100 is normal').setRequired(true).setMinValue(0).setMaxValue(200)),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    const percent = i.options.getInteger('percent', true);
    bot.voice.setVolume(percent);
    return `Volume ${percent} %. 🔊`;
  }, 'change the volume yet (it needs an Opus encoder)'),
);
