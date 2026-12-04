import { host } from './host.mjs';

export const write = (...a) => host.call('log.write', a);
