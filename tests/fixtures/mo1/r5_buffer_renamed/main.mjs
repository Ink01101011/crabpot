import { btoa as enc } from 'node:buffer';
import { atob as dec } from 'node:buffer';
export function probe() { return dec(enc("crab")) + "," + enc("\u00ff"); }
