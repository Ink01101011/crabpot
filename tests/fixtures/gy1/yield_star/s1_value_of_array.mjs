function* g(v) { const r = yield* v; yield r === undefined; yield typeof r; }
export function probe() { return JSON.stringify([[...g([1])], [...g('ab')], [...g(new Set([1]))], [...g(new Map())]]); }
