// A recording host: every import call is logged; answers can be set per function.
export const host = {
  calls: [],
  answers: new Map(),
  reset() {
    this.calls = [];
    this.answers = new Map();
  },
  /** Sets what `fn` (`messages.send`) returns, or `{ error: HostError }` to throw it. */
  answer(fn, value) {
    this.answers.set(fn, value);
  },
  call(fn, args) {
    this.calls.push({ fn, args });
    const a = this.answers.get(fn);
    if (a && typeof a === 'object' && 'error' in a) {
      const e = new Error('host error');
      e.payload = a.error;
      throw e;
    }
    return typeof a === 'function' ? a(...args) : a;
  },
  last(fn) {
    return this.calls.filter((c) => c.fn === fn).at(-1);
  },
};
