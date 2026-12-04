import { host } from './host.mjs';

export const open = (...a) => host.call('audio.open', a);
export const writeOpus = (...a) => host.call('audio.writeOpus', a);
export const writePcm = (...a) => host.call('audio.writePcm', a);
export const bufferedMs = (...a) => host.call('audio.bufferedMs', a);
export const clear = (...a) => host.call('audio.clear', a);
export const close = (...a) => host.call('audio.close', a);
