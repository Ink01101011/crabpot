import { A, fromA } from './shared/cycle_a.ts';
import { B, fromB } from './shared/cycle_b.ts';
import * as state from './shared/state.mjs';
import { counter, history, inc } from './shared/state.mjs';
export function probe() {
  const h = history;
  const out: unknown[] = [fromA(), fromB(), new A().peer(), new B().peer(), counter, state.counter];
  inc(); inc(5);
  const c0 = counter;
  state.inc();
  out.push(c0, counter, state.counter, h, h === state.history);
  function f(counter: number, history: string) { const state = { counter: -1 }; return counter + history.length + state.counter; }
  out.push(f(2, 'abc'), Object.entries(state).map(([k, v]) => k + ':' + typeof v));
  return JSON.stringify(out);
}
