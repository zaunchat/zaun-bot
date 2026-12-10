// The bot instance and what every command module shares: buttons, the queue text, answers.
import { ActionRowBuilder, Bot, ButtonBuilder, ButtonStyle, SlashCommandBuilder, ZaunError, type Interaction } from '@zaun/bot/classic';

export const bot = new Bot();

export const controls = () => new ActionRowBuilder().addComponents(
  new ButtonBuilder().setCustomId('music:pause').setLabel('Pause').setEmoji('⏸️').setStyle(ButtonStyle.Secondary),
  new ButtonBuilder().setCustomId('music:resume').setLabel('Resume').setEmoji('▶️').setStyle(ButtonStyle.Secondary),
  new ButtonBuilder().setCustomId('music:skip').setLabel('Skip').setEmoji('⏭️').setStyle(ButtonStyle.Primary),
  new ButtonBuilder().setCustomId('music:stop').setLabel('Stop').setEmoji('⏹️').setStyle(ButtonStyle.Danger),
);

const STATUS = { idle: 'idle', playing: 'playing', paused: 'paused', 'auto-paused': 'waiting for listeners' } as const;

const LOOP = { off: '', track: ' 🔂', queue: ' 🔁' } as const;

/** What is playing and what comes next. */
export function queueText(): string {
  const s = bot.voice.state();
  const lines = [`Now ${STATUS[s.status]}: **${s.current ?? 'nothing'}**${LOOP[s.loopMode]}`];
  s.queued.forEach((t, n) => lines.push(`${n + 1}. ${t ?? 'untitled'}`));
  return lines.join('\n');
}

/**
 * Runs `f`, answering the invoker privately with its result or the host's refusal. `UNSUPPORTED`
 * is a host that predates the call: say so plainly, nothing else is wrong.
 */
export function act(i: Interaction, f: () => string, what = 'do that'): void {
  if (!i.isRepliable() || !('reply' in i)) return;
  try {
    i.reply({ content: f(), ephemeral: true });
  } catch (e) {
    const why = e instanceof ZaunError && e.isUnsupported() ? `This host can't ${what}.`
      : `Could not ${what}: ${e instanceof ZaunError ? e.code : String(e)}`;
    i.reply({ content: why, ephemeral: true });
  }
}

/** A command without options that answers privately. */
export const simple = (name: string, description: string, run: () => string, what?: string) =>
  bot.command(new SlashCommandBuilder().setName(name).setDescription(description), (i) => act(i, run, what));
