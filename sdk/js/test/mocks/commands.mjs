import { host } from './host.mjs';

export const set = (...a) => host.call('commands.set', a);
