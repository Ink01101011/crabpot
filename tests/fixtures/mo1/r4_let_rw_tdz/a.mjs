import { fromB } from './b.mjs';
export function inc() { x = x + 1; return x; }
export function incLog() { x = log.length + x; return x; }
export const log = [];
export let x = 1;
export const r = fromB;
