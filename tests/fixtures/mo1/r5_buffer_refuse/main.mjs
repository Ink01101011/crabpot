import { transcode } from 'node:buffer';
export function probe() { return String(transcode(new Uint8Array([104]), "utf8", "latin1")); }
