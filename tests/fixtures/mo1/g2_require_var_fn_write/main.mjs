import m from './lib.js';
export function probe() { return [m.before, m.s, m.after, m.read()].join(); }
