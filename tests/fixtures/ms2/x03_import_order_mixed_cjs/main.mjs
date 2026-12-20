import log from './log.cjs'
import { e } from './e.mjs'
import c from './c.js'
import d from './d.js'
log.push('main')
export function probe() { return JSON.stringify([log, c, d, e]) }
