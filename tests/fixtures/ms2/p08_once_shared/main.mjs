import log from './log.js'
import a from './a.js'
import b from './b.js'
import c from './c.js'
export function probe() {
  return JSON.stringify([log, a, b, c])
}
