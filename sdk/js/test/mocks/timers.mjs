import { host } from './host.mjs';

export const after = (...a) => host.call('timers.after', a);
export const every = (...a) => host.call('timers.every', a);
export const cancel = (...a) => host.call('timers.cancel', a);
