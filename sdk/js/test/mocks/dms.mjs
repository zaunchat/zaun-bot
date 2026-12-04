import { host } from './host.mjs';

export const open = (...a) => host.call('dms.open', a);
export const close = (...a) => host.call('dms.close', a);
export const listOpen = (...a) => host.call('dms.listOpen', a);
