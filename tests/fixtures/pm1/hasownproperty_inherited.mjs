function F() { this.own = 1; }
F.prototype.inh = 2;
export function probe() { const a = new F(); return [Object.hasOwn(a, 'own'), Object.hasOwn(a, 'inh'), 'inh' in a, 'own' in a, 'zzz' in a, a.inh, JSON.stringify(Object.getOwnPropertyNames(a))].join('|'); }
