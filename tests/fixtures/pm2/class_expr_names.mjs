class E1 extends Error { }
const X = class extends E1 { };
let Y; Y = class extends E1 { };
const W = class Zed extends E1 { };
export function probe() { const e = new X('a'); return [X.name, Y.name, W.name, e instanceof E1, e instanceof X, e.message, e.constructor === X].join('|'); }
