export let m = 1;
export function bump() { m++; return m; }
export class $Q { v = 7; }
import { up } from './b/x.ts';
export const viaUp = () => up();
