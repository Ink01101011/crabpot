import x from './sub/x.js'
import { y } from './y.js'
export function probe() {
  return JSON.stringify([x, y])
}
