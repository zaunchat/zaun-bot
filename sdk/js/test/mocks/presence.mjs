import { host } from './host.mjs';

export const set = (...a) => host.call('presence.set', a);
export const setStatusText = (...a) => host.call('presence.setStatusText', a);
