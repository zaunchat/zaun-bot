declare module 'zaun:bot/log@0.4.0' {
  export function write(level: Level, message: string): void;
  /**
   * # Variants
   * 
   * ## `"trace"`
   * 
   * ## `"debug"`
   * 
   * ## `"info"`
   * 
   * ## `"warn"`
   * 
   * ## `"error"`
   */
  export type Level = "trace" | "debug" | "info" | "warn" | "error";
}
