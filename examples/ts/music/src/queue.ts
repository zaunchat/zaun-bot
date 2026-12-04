// Queue commands: `/remove`, `/move`, `/shuffle`, `/clear`, `/loop`. Hosts without queue control
// answer `UNSUPPORTED`; the bot says so, and the older commands keep working.
import { SlashCommandBuilder, ZaunError, type LoopMode } from '@zaun/bot';
import { act, bot, simple } from './bot.js';

const position = (o: import('@zaun/bot').OptionBuilder, name: string, description: string) =>
  o.setName(name).setDescription(description).setRequired(true).setMinValue(1).setMaxValue(100);

bot.command(
  new SlashCommandBuilder().setName('remove').setDescription('Remove a track from the queue')
    .addIntegerOption((o) => position(o, 'position', 'Its number in /queue')),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    try {
      return `Removed **${bot.voice.remove(i.options.getInteger('position', true) - 1) ?? 'untitled'}**.`;
    } catch (e) {
      if (e instanceof ZaunError && e.code === 'NOT_FOUND') return 'There is no such track in /queue.';
      throw e;
    }
  }, 'edit the queue yet'),
);

bot.command(
  new SlashCommandBuilder().setName('move').setDescription('Move a track in the queue')
    .addIntegerOption((o) => position(o, 'from', 'Its number in /queue'))
    .addIntegerOption((o) => position(o, 'to', 'Its new number')),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    const to = i.options.getInteger('to', true);
    bot.voice.moveTrack(i.options.getInteger('from', true) - 1, to - 1);
    return `Moved to #${to}.`;
  }, 'edit the queue yet'),
);

simple('shuffle', 'Shuffle the queue', () => (bot.voice.shuffle(), 'Shuffled. 🔀'), 'shuffle yet');
simple('clear', 'Empty the queue, keep the current track',
  () => (bot.voice.clearQueue(), 'Queue cleared; the current track plays on.'),
  'clear the queue yet (use /stop to stop everything)');

const LOOPED: Record<LoopMode, string> = { off: 'Loop off.', track: 'Repeating this track. 🔂', queue: 'Repeating the queue. 🔁' };

bot.command(
  new SlashCommandBuilder().setName('loop').setDescription('Repeat the track or the queue')
    .addStringOption((o) => o.setName('mode').setDescription('What happens when a track ends').setRequired(true).addChoices(
      { name: 'Off: go on to the next track', value: 'off' },
      { name: 'Track: repeat the current track', value: 'track' },
      { name: 'Queue: requeue each track at the end', value: 'queue' },
    )),
  (i) => act(i, () => {
    if (!i.isChatInputCommand()) return '';
    const mode = i.options.getString('mode', true) as LoopMode;
    bot.voice.setLoop(mode);
    return LOOPED[mode] ?? LOOPED.off;
  }, 'loop yet'),
);
