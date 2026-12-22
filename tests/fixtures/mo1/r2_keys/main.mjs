import { ns } from './barrel.mjs';
export function probe() { return Object.keys(ns).join(",") + "|" + ns.a + ns.b + ns.f() + ns.default; }
