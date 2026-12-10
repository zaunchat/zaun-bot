import { host } from './host.mjs';

export const get = (...a) => host.call('communitySettings.get', a);
export const edit = (...a) => host.call('communitySettings.edit', a);
