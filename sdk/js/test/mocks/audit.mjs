import { host } from './host.mjs';

export const list = (...a) => host.call('audit.list', a);
export const query = (...a) => host.call('audit.query', a);
