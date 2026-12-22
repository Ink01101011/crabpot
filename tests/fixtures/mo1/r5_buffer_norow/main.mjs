import { isUtf8 } from 'node:buffer';
export function probe() { return String(isUtf8(new Uint8Array([104]))); }
