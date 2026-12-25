function* inner(k) { yield 1; if (k === 0) return null; if (k === 1) return 0; if (k === 2) return; if (k === 3) return [1]; }
function* outer() { for (let k = 0; k < 5; k++) { const r = yield* inner(k); yield [r === null, r === undefined, r === 0, typeof r]; } }
export function probe() { return JSON.stringify([...outer()]); }
