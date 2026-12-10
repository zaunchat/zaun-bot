import { host } from './host.mjs';

export const mute = (...a) => host.call('voiceModeration.mute', a);
export const deafen = (...a) => host.call('voiceModeration.deafen', a);
export const move = (...a) => host.call('voiceModeration.move', a);
export const disconnect = (...a) => host.call('voiceModeration.disconnect', a);
