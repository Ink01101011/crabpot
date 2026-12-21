import { v as va, setA } from './a/c.mjs';
import { v as vb, setB } from './b/c.mjs';
setA();
export function probe() { return JSON.stringify([va, vb]); }
