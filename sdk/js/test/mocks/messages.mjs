import { host } from './host.mjs';

export const send = (...a) => host.call('messages.send', a);
export const edit = (...a) => host.call('messages.edit', a);
const _delete = (...a) => host.call('messages.delete', a);
export { _delete as delete };
export const react = (...a) => host.call('messages.react', a);
export const unreact = (...a) => host.call('messages.unreact', a);
export const history = (...a) => host.call('messages.history', a);
export const upload = (...a) => host.call('messages.upload', a);
export const dm = (...a) => host.call('messages.dm', a);
export const bulkDelete = (...a) => host.call('messages.bulkDelete', a);
export const pin = (...a) => host.call('messages.pin', a);
export const unpin = (...a) => host.call('messages.unpin', a);
export const pins = (...a) => host.call('messages.pins', a);
export const get = (...a) => host.call('messages.get', a);
