import { host } from './host.mjs';

export const permissionsOf = (...a) => host.call('access.permissionsOf', a);
export const myPermissions = (...a) => host.call('access.myPermissions', a);
