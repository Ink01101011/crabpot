// J105-LM8 (own_methods): an object's own method answers, whatever it answers (J105-LMR3 B1, B2; J105-LMR4 B2).
// Each answer is used: printed at once it hides what is claimed of it.
const S = (v: any): string => JSON.stringify(v, (_k, x) => (x === undefined ? 'U' : x));
const answers: any[] = ['mine', '\u{1F600}', '', 0, 1, null, undefined, true, { length: 'mine' }, {}];
function splitBound(o: any): string { const r = o.split(','); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function splitDirect(o: any): string { return S([o.split(',') === true, o.split(',') === 1, !o.split(','), o.split(',') ? 1 : 0, o.split(',') == null, o.split(',') == 1]); }
function includesBound(o: any): string { const r = o.includes('a'); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function includesDirect(o: any): string { return S([o.includes('a') === true, o.includes('a') === 1, !o.includes('a'), o.includes('a') ? 1 : 0, o.includes('a') == null, o.includes('a') == 1]); }
function hasBound(o: any): string { const r = o.has('a'); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function hasDirect(o: any): string { return S([o.has('a') === true, o.has('a') === 1, !o.has('a'), o.has('a') ? 1 : 0, o.has('a') == null, o.has('a') == 1]); }
function deleteBound(o: any): string { const r = o.delete('a'); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function deleteDirect(o: any): string { return S([o.delete('a') === true, o.delete('a') === 1, !o.delete('a'), o.delete('a') ? 1 : 0, o.delete('a') == null, o.delete('a') == 1]); }
function toFixedBound(o: any): string { const r = o.toFixed(2); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function toFixedDirect(o: any): string { return S([o.toFixed(2) === true, o.toFixed(2) === 1, !o.toFixed(2), o.toFixed(2) ? 1 : 0, o.toFixed(2) == null, o.toFixed(2) == 1]); }
function keysBound(o: any): string { const r = o.keys(); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function keysDirect(o: any): string { return S([o.keys() === true, o.keys() === 1, !o.keys(), o.keys() ? 1 : 0, o.keys() == null, o.keys() == 1]); }
function valuesBound(o: any): string { const r = o.values(); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function valuesDirect(o: any): string { return S([o.values() === true, o.values() === 1, !o.values(), o.values() ? 1 : 0, o.values() == null, o.values() == 1]); }
function entriesBound(o: any): string { const r = o.entries(); return S([r === true, r === 1, !r, r ? 1 : 0, r == null, r == 1, r?.length, r?.length === 'mine']); }
function entriesDirect(o: any): string { return S([o.entries() === true, o.entries() === 1, !o.entries(), o.entries() ? 1 : 0, o.entries() == null, o.entries() == 1]); }
function splitLength(o: any): any { return o.split(',').length; }
function splitLimit(o: any): string { const r = o.split(',', 2); return S([r.length, o.split(',', 2).length]); }
function includesFrom(o: any): string { const r = o.includes('a', 1); return S([r === true, !r, r ? 1 : 0, o.includes('a', 1) === true]); }
function textOf(up: any, v: any): string { const o: any = Object.create(up); if (up === null) { o.toString = () => v; } const r = o.toString(); return S([!r, r ? 1 : 0, r === 1, r == null, !o.toString(), o.toString() ? 1 : 0, o.toString() == null]); }
function builtins(): string { const m = new Map([['a', 1]]); const s = `${1},2`; const xs = [1, 2]; return S([m.has('a') === true, !m.has('b'), s.split(',').length, s.includes('1') ? 1 : 0, xs.includes(2) === true, [...m.keys()], (2.5).toFixed(1) + 1, m.delete('a') === true]); }
export function probe(): string {
  const told: string[] = [builtins()];
  for (const v of answers) {
    told.push(splitBound({ split: () => v }), splitDirect({ split: () => v }), splitDirect(Object.create({ split: () => v })));
    told.push(includesBound({ includes: () => v }), includesDirect({ includes: () => v }), includesDirect(Object.create({ includes: () => v })));
    told.push(hasBound({ has: () => v }), hasDirect({ has: () => v }), hasDirect(Object.create({ has: () => v })));
    told.push(deleteBound({ delete: () => v }), deleteDirect({ delete: () => v }), deleteDirect(Object.create({ delete: () => v })));
    told.push(toFixedBound({ toFixed: () => v }), toFixedDirect({ toFixed: () => v }), toFixedDirect(Object.create({ toFixed: () => v })));
    told.push(keysBound({ keys: () => v }), keysDirect({ keys: () => v }), keysDirect(Object.create({ keys: () => v })));
    told.push(valuesBound({ values: () => v }), valuesDirect({ values: () => v }), valuesDirect(Object.create({ values: () => v })));
    told.push(entriesBound({ entries: () => v }), entriesDirect({ entries: () => v }), entriesDirect(Object.create({ entries: () => v })));
    told.push(textOf(null, v), textOf({ toString: () => v }, v), includesFrom({ includes: () => v }));
  }
  for (const v of answers) {
    if (v !== null && v !== undefined) {
      told.push(S(splitLength({ split: () => v })), splitLimit({ split: () => v }), S(splitLength({ get split() { return () => v; } })));
    }
  }
  return told.join('\n');
}
