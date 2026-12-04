import { host } from './host.mjs';

export const join = (...a) => host.call('voice.join', a);
export const leave = (...a) => host.call('voice.leave', a);
export const play = (...a) => host.call('voice.play', a);
export const enqueue = (...a) => host.call('voice.enqueue', a);
export const skip = (...a) => host.call('voice.skip', a);
export const stop = (...a) => host.call('voice.stop', a);
export const pause = (...a) => host.call('voice.pause', a);
export const resume = (...a) => host.call('voice.resume', a);
export const push = (...a) => host.call('voice.push', a);
export const endStream = (...a) => host.call('voice.endStream', a);
export const state = (...a) => host.call('voice.state', a);
export const remove = (...a) => host.call('voice.remove', a);
export const move = (...a) => host.call('voice.move', a);
export const shuffle = (...a) => host.call('voice.shuffle', a);
export const clearQueue = (...a) => host.call('voice.clearQueue', a);
export const setLoop = (...a) => host.call('voice.setLoop', a);
export const seek = (...a) => host.call('voice.seek', a);
