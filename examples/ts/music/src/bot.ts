// The client and what every command module shares: buttons, the queue text, answers.
import {
  ActionRowBuilder, ButtonBuilder, ButtonStyle, Client, SlashCommandBuilder, ZaunError, type RepliableInteraction,
} from '@zaun/bot';

export const client = new Client();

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
  const s = client.voice.state();
  const lines = [`Now ${STATUS[s.status]}: **${s.current ?? 'nothing'}**${LOOP[s.loopMode]}`];
  s.queued.forEach((t, n) => lines.push(`${n + 1}. ${t ?? 'untitled'}`));
  return lines.join('\n');
}

/**
 * Runs `f`, answering the invoker privately with its result or the host's refusal. `UNSUPPORTED`
 * is a host that predates the call: say so plainly, nothing else is wrong.
 */
export async function act(i: RepliableInteraction, f: () => string, what = 'do that'): Promise<void> {
  let content: string;
  try {
    content = f();
  } catch (e) {
    content = e instanceof ZaunError && e.isUnsupported() ? `This host can't ${what}.`
      : `Could not ${what}: ${e instanceof ZaunError ? e.code : String(e)}`;
  }
  await i.reply({ content, ephemeral: true });
}

/** A command without options that answers privately. */
export const simple = (name: string, description: string, run: () => string, what?: string) =>
  client.commands.add(new SlashCommandBuilder().setName(name).setDescription(description), (i) => act(i, run, what));
