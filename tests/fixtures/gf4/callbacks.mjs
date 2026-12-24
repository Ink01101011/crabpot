// J105-GF4: a closure made in a callback that a builtin runs at once, inside a loop, reads its own iteration's binding.
class Keep {
  constructor(list) { this.list = list; }
  map(f) { this.list.push(f); return this; }
  forEach(f) { this.list.push(f); }
}
const run = (body) => { const fs = []; body(fs); return [fs.map((f) => f()), fs.map((f) => f())]; };
export function probe() {
  const out = [];
  const t = (body) => { out.push(JSON.stringify(run(body))); };
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { fs.push(() => i); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) fs.push(...['a', 'b'].map((x) => () => x + i)); });
  t((fs) => { for (let i = 0; i < 2; i++) { ['a'].forEach(function () { ['b'].map(() => { [2, 1].sort((a, b) => { fs.push(() => i); return a - b; }); }); }); } });
  // a write after the capture, in the body, in the callback, in the closure, in another callback
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { fs.push(() => i); }); i += 0.5; fs.push(() => i); i -= 0.5; } });
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { const g = () => i; i += 0.25; fs.push(g); i -= 0.25; }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { fs.push(() => { i += 5; return i; }); fs.push(() => i); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; fs.push(() => c); ['a'].forEach(() => { c += 10; }); } });
  t((fs) => { for (let v of [1, 2]) { fs.push(() => v); ['a'].forEach(() => { ['b'].forEach(() => { v = v * 3; }); }); } });
  t((fs) => { for (let i = 0; i < 2; i++) { let c = i; for (let j = 0; j < 2; j++) { fs.push(() => c); ['a'].forEach(() => { c += 1; }); } } });
  t((fs) => { for (const v of [[1, 2], [3]]) { let low = 9; v.forEach((x) => { if (x < low) low = x; }); fs.push(() => low); } });
  // a binding the callback only reads beside a head it writes; a catch binding; loops within loops
  t((fs) => { for (let i = 0; i < 3; i++) { const c = i * 2; let low = 0; ['a', 'b'].forEach(() => { low += i; fs.push(() => c); }); fs.push(() => low); } });
  t((fs) => { for (let i = 0; i < 3; i++) { try { throw new Error('e' + i); } catch (e) { ['a'].forEach(() => { fs.push(() => e.message + i); }); } } });
  t((fs) => { for (let i = 0; i < 2; i++) { ['a'].forEach(() => { for (let j = 0; j < 2; j++) { ['b'].forEach(() => { fs.push(() => i * 10 + j); }); } }); } });
  // a class, an object literal and a default value made in the callback
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { class K { f = () => i; } fs.push(new K().f); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach(() => { const o = { get g() { return i; } }; fs.push(() => o.g); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { ['a'].forEach((x, n, all, y = () => i) => { fs.push(y); }); } });
  // a program's own method of a builtin's name keeps the arrow it is given
  t((fs) => { const k = new Keep(fs); for (let i = 0; i < 3; i++) { k.map(() => i).forEach(() => i * 2); } });
  t((fs) => { const k = new Keep(fs); for (let i = 0; i < 3; i++) { [k].forEach((o) => o.map(() => i)); } });
  t((fs) => { const k = new Keep(fs); for (let i = 0; i < 3; i++) { let c = i; k?.map(() => c); c += 10; k.forEach(() => (c += 1)); } });
  return out.join('\n');
}
