import { log } from './log.mjs';
import { x } from './re.mjs';
import { bump } from './o.mjs';
bump();
export function probe() { return JSON.stringify([log, x]); }
