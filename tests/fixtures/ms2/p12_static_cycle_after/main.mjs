import a from './a.js'
import b from './b.js'
export function probe() {
  return JSON.stringify([a, b])
}
