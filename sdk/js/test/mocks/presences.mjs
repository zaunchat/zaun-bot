import { host } from './host.mjs';

export const get = (...a) => host.call('presences.get', a);
export const list = (...a) => host.call('presences.list', a);
