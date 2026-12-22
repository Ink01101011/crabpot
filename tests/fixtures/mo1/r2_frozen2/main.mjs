import { ns } from './barrel.mjs';
export function probe() { return Object.isFrozen(ns) + "," + ("a" in ns) + "," + ns.nope + "," + JSON.stringify(Object.entries(ns).filter(([k]) => k !== "f")); }
