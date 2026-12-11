/// <reference path="./zaun-bot-types.d.ts" />
declare module 'zaun:bot/commands@1.2.0' {
  /**
   * @throws {Error & { payload: HostError }} The error of the result, as the `payload` of the thrown error.
   */
  export function set(commands: Array<ApplicationCommand>): Array<RegisteredCommand>;
  export type HostError = import('zaun:bot/types@1.2.0').HostError;
  export type ApplicationCommand = import('zaun:bot/types@1.2.0').ApplicationCommand;
  export type RegisteredCommand = import('zaun:bot/types@1.2.0').RegisteredCommand;
}
