import { log, attempt } from './log.mjs';
import { B as Z } from './b.mjs';
import * as nb from './b.mjs';
log.push(attempt(() => Z));
log.push(attempt(() => nb.B));
export const a = 1;
