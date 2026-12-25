const FROZEN = [1, 2];
function* g() { const m = new Map([['a', 1]]); yield* m; m.set('b', 2); yield* m; const s = 'x' + 'y😀'; yield* s; yield* FROZEN; yield* [3, , 4]; yield* [5, 6].map((x) => x * 2); yield* Object.keys({ q: 1 }); yield* new Set('aab'); yield* [].entries(); yield* ['w'].entries(); yield* new Uint8Array([7, 8]); }
export function probe() { const o = [...g()]; o[1][1] = 'changed'; return JSON.stringify([o.map((x) => x === undefined ? 'U' : x), FROZEN]); }
