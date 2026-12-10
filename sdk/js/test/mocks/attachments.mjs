import { host } from './host.mjs';

export const download = (...a) => host.call('attachments.download', a);
export const read = (...a) => host.call('attachments.read', a);
