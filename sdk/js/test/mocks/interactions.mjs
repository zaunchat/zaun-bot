import { host } from './host.mjs';

export const respond = (...a) => host.call('interactions.respond', a);
export const followup = (...a) => host.call('interactions.followup', a);
export const editOriginal = (...a) => host.call('interactions.editOriginal', a);
export const deleteOriginal = (...a) => host.call('interactions.deleteOriginal', a);
