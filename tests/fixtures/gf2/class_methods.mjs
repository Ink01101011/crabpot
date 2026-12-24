// J105-GF2 item 3: a class, or a native error constructor, stored as `toString`, `valueOf`, `toJSON` or
// `[Symbol.toPrimitive]` is called without `new` by a conversion.
class C { constructor(a) { this.a = a; } }
class I { toString = C; toJSON = C; }
class V { valueOf = C; }
const E = { any: Error, type: TypeError };
export function probe() {
  const o = [];
  const t = f => { let r; try { r = f(); r = typeof r === 'object' ? JSON.stringify(r) : String(r); } catch (e) { r = e.name + ': ' + e.message; } o.push(r); };
  t(() => ({ toString: C }) + 'x');
  t(() => ({ valueOf: C }) - 1);
  t(() => `${{ toString: C }}`);
  t(() => String({ toString: C }));
  t(() => JSON.stringify({ toJSON: C }));
  t(() => JSON.stringify([{ toJSON: C }]));
  t(() => ({ [Symbol.toPrimitive]: C }) - 1);
  t(() => ({ [Symbol.toPrimitive]: C }) + '');
  t(() => [{ toString: C }].join());
  t(() => ({ toString: C }) < 1);
  t(() => ({})[{ toString: C }]);
  t(() => ({ toString: C }) == 'x');
  t(() => +{ valueOf: C });
  t(() => Object.create({ toString: C }) + '');
  t(() => Object.create({ valueOf: C }) - 1);
  t(() => JSON.stringify(Object.create({ toJSON: C })));
  t(() => String(new I()));
  t(() => new V() - 1);
  t(() => new V() + '');
  t(() => ({ [Symbol.toStringTag]: 'q', valueOf: C }) - 1);
  t(() => ({ toString: Map }) + '');
  t(() => ({ toString: 5 }) + '');
  t(() => ({ toString: 5, valueOf: C }) - 1);
  t(() => 'a,b'.split({ toString: C }));
  t(() => new Date({ valueOf: C }));
  t(() => JSON.stringify({ toJSON: 5 }));
  t(() => ({ toString: Error }) + ''); t(() => +{ valueOf: TypeError }); t(() => JSON.stringify({ a: { toJSON: Error } }));
  t(() => `${{ [Symbol.toPrimitive]: Error }}`); t(() => `${{ toString: Error, valueOf: () => 'v' }}`);
  t(() => ['a', 'b'].map(E.any).join()); t(() => E.type?.('m') instanceof TypeError); t(() => E.any?.('m').message);
  return o.join('\n');
}
