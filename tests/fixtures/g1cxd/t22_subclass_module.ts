import { K } from './lib.ts';
class S extends K { }
class T extends S { }
const all: any[] = [T];
export function probe(): string { return String(new all[0]().x) }
