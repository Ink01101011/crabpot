function self() { return this; }
const o = { self };
export function probe() { return [o.self() === o, self() === undefined, self.call(o) === o, [o].map(self, 7)[0]].join(','); }
