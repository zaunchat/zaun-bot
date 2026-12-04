/**
 * The web APIs the bot's JavaScript engine (StarlingMonkey, inside the component) provides and
 * the SDK uses. Declared here instead of pulling in the whole DOM library.
 */
declare class TextEncoder {
  encode(input?: string): Uint8Array;
}
declare class TextDecoder {
  constructor(label?: string);
  decode(input?: Uint8Array): string;
}
declare class URL {
  constructor(url: string, base?: string);
  readonly protocol: string;
  readonly hostname: string;
  readonly username: string;
  readonly password: string;
  readonly href: string;
}
