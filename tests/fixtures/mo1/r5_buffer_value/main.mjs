import { btoa } from 'node:buffer';
export function probe() { const f = btoa; return f("x"); }
