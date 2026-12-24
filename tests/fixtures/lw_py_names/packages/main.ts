import { m, bump, $Q } from './index.ts';
import { m as n, viaUp } from './a/index.ts';
import * as I from './index.ts';
console.log(m, bump(), m, n, new $Q().v);
console.log(viaUp());
console.log(m, n, I.m, I.bump(), I.m);
