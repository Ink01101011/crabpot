// J105-MA1 (C02): an import cycle whose bindings are read only when a function runs (live).
import { isEven } from './even.js';
import { isOdd } from './odd.js';

export function probe() {
  return JSON.stringify([isEven(10), isOdd(7), isEven(3)]);
}
