import a from './a.js'
import { x } from './b.js'
import none from './none.js'
export function probe() {
  return JSON.stringify([a, x, none])
}
