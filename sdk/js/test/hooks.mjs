// Resolves the `zaun:bot/*` host modules to the recording mocks in test/mocks/ (Node module hooks).
import { registerHooks } from 'node:module';

const mocks = new URL('./mocks/', import.meta.url);

registerHooks({
  resolve(specifier, context, next) {
    const m = /^zaun:bot\/([a-z-]+)(?:@|$)/.exec(specifier);
    if (m) return { url: new URL(`${m[1]}.mjs`, mocks).href, shortCircuit: true };
    return next(specifier, context);
  },
});
