import { host } from './host.mjs';

export const list = (...a) => host.call('audit.list', a);
