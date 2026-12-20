// J105-MA1 (Finding 0): an `.mjs` module importing another `.mjs` one.
import { join } from './words.mjs';

export function probe() {
  return join(['a', 'b', 'c'], '-') + '|' + join([], '+');
}
