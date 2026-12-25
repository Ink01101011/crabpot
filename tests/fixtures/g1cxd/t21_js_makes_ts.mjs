import { K } from './lib.ts';
export function probe() { return String(new K().x) + String([K].map((C) => new C().x)[0]) }
