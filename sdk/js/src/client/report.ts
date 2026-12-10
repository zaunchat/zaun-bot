/** Running listeners and handlers: errors go to `error` listeners, the log, and the invoker. */

import { log } from '../api.js';
import { UserError, errorSentence } from '../guards.js';
import { toBody } from '../message.js';
import * as w from '../wit.js';
import type { BaseInteraction } from './interactions/base.js';

/**
 * Runs `f`, reporting a thrown error or a rejected promise: to `onError` (unless it is a
 * `UserError`) and the log, and, for an interaction, to the invoker as an ephemeral answer (or a
 * follow-up once it was answered): a `UserError`'s words, a sentence for a host refusal, else
 * "Something went wrong."
 */
export function guarded(f: () => unknown, where: string, onError: (e: Error) => void, i?: BaseInteraction): void {
  const fail = (e: unknown): void => {
    if (!(e instanceof UserError)) {
      log.error(`${where}:`, e);
      onError(e instanceof Error ? e : new Error(String(e)));
    }
    if (i?.isRepliable()) answer(i, errorSentence(e));
  };
  try {
    const r = f();
    if (r && typeof (r as Promise<unknown>).then === 'function') (r as Promise<unknown>).then(undefined, fail);
  } catch (e) {
    fail(e);
  }
}

function answer(i: BaseInteraction, sentence: string): void {
  const body = toBody({ content: sentence, ephemeral: true });
  try {
    if (i.replied || i.deferred) w.interactions.followup(i.id, body);
    else w.interactions.respond(i.id, { tag: 'message', val: body });
    i.replied = true;
  } catch {
    // Too late, or answered elsewhere: nothing more to do.
  }
}
