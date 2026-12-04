import { host } from './host.mjs';

export const fetch = (...a) => host.call('http.fetch', a);
