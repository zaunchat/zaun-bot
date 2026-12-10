import { host } from './host.mjs';

export const messages = (...a) => host.call('search.messages', a);
