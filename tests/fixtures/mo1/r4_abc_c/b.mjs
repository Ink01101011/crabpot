import { log, attempt } from './log.mjs';
import { cv } from './c.mjs';
export const bv = "B";
log.push("b sees c=" + attempt(() => cv));
