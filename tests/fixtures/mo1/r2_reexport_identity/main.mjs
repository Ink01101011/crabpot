import { ns } from './barrel.mjs';
import * as direct from './m.mjs';
export function probe() { return String(ns === direct); }
