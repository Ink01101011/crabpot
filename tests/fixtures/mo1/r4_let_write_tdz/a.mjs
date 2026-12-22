import { fromB } from './b.mjs';
export function setX(v) { x = v; return "set"; }
export function setBoth(v) { x = y = v; return "both"; }
export let x = 1;
export let y = 1;
export const r = fromB;
