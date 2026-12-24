import { key, found, cut } from './keys.mjs';
const parts = s => ({ length: 7, 0: 'z', 1: s });
const nine = () => 9;
const uses = {
  split_at: p => 'a,b'.split(p)[0],
  split_length: p => 'a,b'.split(p).length + 1,
  split_held: p => { const v = 'a,b'.split(p); return [v[0], v.length, v ? 1 : 2, Array.isArray(v)]; },
  split_limit: p => { const v = 'a,b'.split(p, 5); return [v[0], v.length]; },
  split_loop: p => { const r = []; for (const q of [',', p]) { const v = 'a,b'.split(q); r.push(v[0], v.length + 1); } return r; },
  split_count: p => { let n = 0; for (let i = 0; i < 2; i++) n += 'a,b'.split(p).length; return n; },
};
const texts = {
  length: v => v.length,
  added: v => v + 'z',
};
function replaced(p) {
  const once = 'a,b'.replace(p, 'x'), all = 'a,b'.replaceAll(p, 'x');
  return [once + 1, once === 9, once ? 't' : 'f', 'a,b'.replace(p, 'x').length, all + 1, 'a,b'.replaceAll(p, 'x') + 'z', texts.added(once)];
}
function searched(p) {
  const at = 'ab'.search(p);
  return [at + 1, at - 1, 'ab'.search(p) + 1, 'ab'.search(p) > 5, 'ab'.search(p) === 'found', typeof at];
}
function matched(p) {
  const out = [];
  for (const m of 'a,b'.matchAll(p)) out.push(m + 1);
  return out;
}
class Late {}
const ways = f => {
  const literal = { [Symbol.split]: f };
  const byKey = { [key]: undefined };
  byKey[key] = f;
  const written = {};
  const S = Symbol;
  written[S.split] = f;
  const built = {};
  built[Symbol['spl' + 'it']] = f;
  const taken = {};
  const { split: k } = Symbol;
  taken[k] = f;
  const far = {};
  Object.defineProperty(far, globalThis['Sym' + 'bol'].split, { value: f });
  const late = new Late();
  late[Symbol.split] = f;
  return { literal, written, built, taken, far, late, child: Object.create(literal), proxy: new Proxy({}, { get: () => f }) };
};
export function probe() {
  const out = [];
  const t = (n, f) => { let r; try { r = f(); } catch (e) { r = e.name + ': ' + e.message; } out.push(n + ' ' + JSON.stringify(r)); };
  const made = ways(parts);
  for (const n of Object.keys(made)) for (const u of Object.keys(uses)) t(n + ' ' + u, () => uses[u](made[n]));
  t('replace', () => replaced({ [Symbol.replace]: nine }));
  t('replace zero', () => replaced({ [Symbol.replace]: () => 0 }));
  t('search', () => searched(found));
  t('matchAll', () => matched({ [Symbol.matchAll]: () => [4, 5] }));
  t('builtin', () => [cut('a,b'), 'a,b'.split(/,/).length + 1, 'a,b'.replace(/,/, '') + 1, 'a,b'.search(/,/) + 1]);
  return out.join('\n');
}
