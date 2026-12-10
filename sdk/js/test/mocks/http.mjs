import { host } from './host.mjs';

export const fetch = (...a) => host.call('http.fetch', a);
export const fetchStream = (...a) => host.call('http.fetchStream', a);
export const readStream = (...a) => host.call('http.readStream', a);
export const closeStream = (...a) => host.call('http.closeStream', a);
