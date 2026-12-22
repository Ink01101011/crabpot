import { X } from './barrel.mjs';
import { log, attempt } from './log.mjs';
log.push("y sees X=" + attempt(() => X));
export const Y = "Y";
