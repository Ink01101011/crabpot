import { log, attempt } from './log.mjs';
import { av } from './a.mjs';
export const cv = "C";
log.push("c sees a=" + attempt(() => av));
