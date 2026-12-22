import { btoa } from 'node:buffer';
function inner(btoa) { return btoa("q"); }
export function probe() { return inner((s) => s + "!") + btoa("q"); }
