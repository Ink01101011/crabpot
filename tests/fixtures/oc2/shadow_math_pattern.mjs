import { Math as Own } from './own.mjs';
function param(Math) { const { sqrt, PI } = Math; return [sqrt, PI]; }
function local() { const Math = { sqrt: (x) => x + 1, sin: 3 }; const { sqrt } = Math; return [sqrt(1), Math.sin]; }
function builtin() { const { sqrt } = Math; return sqrt(4); }
export function probe() {
  return JSON.stringify([param({ sqrt: 'p', PI: 4 }), local(), builtin(), typeof Own]);
}
