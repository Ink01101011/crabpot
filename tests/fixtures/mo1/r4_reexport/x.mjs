import { YY } from './barrel.mjs';
import { log, attempt } from './log.mjs';
log.push("x sees YY=" + attempt(() => YY));
export const X = "X";
