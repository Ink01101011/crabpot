// J105-GF5: a closure's `def` stands before its statement; an earlier part of that statement writes what it captures.
const run = (body) => { const fs = []; body(fs); return [fs.map((f) => f()), fs.map((f) => f())]; };
export function probe() {
  const out = [];
  const t = (body) => { out.push(JSON.stringify(run(body))); };
  // an earlier call of the chain, an earlier argument, a head binding
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; [1].map((x) => { c += 10; return x; }).forEach(() => fs.push(() => c)); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; const n = [[1].forEach(() => { c += 10; }), [1].map(() => fs.push(() => c))]; fs.push(() => n.length); } });
  t((fs) => { for (let i = 0; i < 6; i++) { [1].map((x) => { i++; return x; }).forEach(() => fs.push(() => i)); } });
  t((fs) => { for (let i = 0; i < 6; i++) { fs.push((i += 1, () => i)); } });
  t((fs) => { for (let v of [1, 2, 3]) { [1].map((x) => { v *= 10; return x; }).forEach(() => fs.push(() => v)); } });
  // `function`, `function*`, a class and an object literal
  t((fs) => { for (let i = 0; i < 6; i++) { [1].map(function (x) { i++; return x; }).forEach(function () { fs.push(function () { return i; }); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; const gs = [[1].map((x) => { c += 10; return x; }), function* () { yield c; }]; fs.push(() => [...gs[1]()][0]); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; [1].map((x) => { c += 10; return x; }).forEach(() => { class K { m() { return c; } } const k = new K(); fs.push(() => k.m()); }); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; [1].map((x) => { c += 10; return x; }).forEach(() => { const o = { get v() { return c; } }; fs.push(() => o.v); }); } });
  // `&&`, `?:`, an `else if` test, a `switch` case, a `return`
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; [1].some(() => { c += 3; return true; }) && fs.push(() => c); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; fs.push([1].some(() => { c += 3; return i > 0; }) ? () => c : () => -c); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; if ([1].some(() => { c += 3; return false; })) c = 0; else if ([1].every(() => { fs.push(() => c); return true; })) fs.push(() => i); } });
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; switch ([1].map((x) => { c += 4; return x; })[0]) { case [1].map((x) => { fs.push(() => c); return x; })[0]: fs.push(() => i); } } });
  t((fs) => { const go = (n) => { for (let i = 0; i < n; i++) { let c = i; if (i === n - 1) return [1].map((x) => { c += 10; return x; }).map(() => () => c * n); } return []; }; fs.push(...go(2), ...go(3)); });
  // the callback itself reads the binding; a loop inside a callback
  t((fs) => { for (let i = 0; i < 3; i++) { let c = i; [1].map((x) => { c += 10; return x; }).forEach((x) => { const now = c + x; fs.push(() => now); }); } });
  t((fs) => { for (let i = 0; i < 2; i++) { let c = i; [1].forEach(() => { for (let j = 0; j < 2; j++) { let d = j; [1].map((x) => { d += 10; c += 1; return x; }).forEach(() => { fs.push(() => c * 100 + d); }); } }); } });
  return out.join('\n');
}
