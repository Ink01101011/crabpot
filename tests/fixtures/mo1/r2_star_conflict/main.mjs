import * as ns from './mid.mjs';
export function probe() { return Object.keys(ns).join(",") + "|" + ("dup" in ns); }
