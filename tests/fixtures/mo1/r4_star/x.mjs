import { Y } from './barrel.mjs';
import { log, attempt } from './log.mjs';
log.push("x sees Y=" + attempt(() => Y));
export const X = "X";
