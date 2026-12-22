import { ns } from './barrel.mjs';
export function probe() { return String(ns[Symbol.toStringTag]) + "," + Object.prototype.toString.call(ns); }
