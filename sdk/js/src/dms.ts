/** Direct messages between the bot and members (capability `dms`). */

import type * as wit from 'zaun:bot/types@1.0.0';
import { call } from './errors.js';
import * as w from './wit.js';

/** The bot's DMs. A member can turn DMs from bots off; then `open` throws `FORBIDDEN`. */
export const dms = {
  /** The DM with `memberId`, opened when there is none. */
  open(memberId: string): wit.Channel {
    return call(() => w.dms.open(memberId));
  },
  /** Hides a DM from the bot's list. */
  close(channelId: string): void {
    call(() => w.dms.close(channelId));
  },
  /** The DMs the bot has open. */
  listOpen(): wit.Channel[] {
    return call(() => w.dms.listOpen());
  },
};
