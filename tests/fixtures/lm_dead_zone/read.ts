// Names read, and written, before their `let` / `const` / class declaration has run, in a function and at module level.
const lines: string[] = [];
function say(name: string, f: () => any): void {
  let answer: string;
  try {
    answer = JSON.stringify(f());
  } catch (e: any) {
    answer = `${e.name}: ${e.message}`;
  }
  lines.push(`${name}: ${answer === undefined ? 'undefined' : answer}`);
}

function plus(): any { return late + 1; }
function through(): any { return plus(); }
const arrow = () => [late];
const holder = { m() { return late; }, k: { f: () => lateFn() } };
class Early { make(): any { return new Late().x; } }
function isLate(v: any): any { return v instanceof Late; }
function dropped(): any { return void late; }
function all(when: string): void {
  say(when + ' plus', plus);
  say(when + ' through', through);
  say(when + ' arrow', arrow);
  say(when + ' method', () => holder.m());
  say(when + ' function value', () => holder.k.f());
  say(when + ' new', () => new Early().make());
  say(when + ' instanceof', () => isLate(1));
  say(when + ' void', dropped);
}
all('before');
try { lines.push(`${late}`); } catch (e: any) { lines.push('direct ' + e.name); }
const late = [1].length;
const lateFn = () => 'called';
class Late { x = 'new'; }
all('after');

say('local', () => { const w = q + 1; const q: any = 5; return [w, q]; });
say('member', () => { const w = q.length; const q = [1]; return [w, q]; });
say('typeof', () => { const w = typeof q; const q = 5; return [w, q]; });
say('void local', () => { const w = void q; const q = 5; return [w, q]; });
say('own value', () => { const q: any = [q]; return q; });
say('own list', () => { const p: any = q + 1, q = 2; return [p, q]; });
say('of itself', () => { for (const q of q as any) return q; return 0; });
say('class', () => { const w = [K]; class K { } return [w, K]; });
say('caught', () => {
  const seen: any[] = [];
  for (let i = 0; i < 2; i++) {
    try { seen.push(q); } catch (e: any) { seen.push(e.name); }
    const q = i;
    seen.push(q);
  }
  return seen;
});
say('siblings', () => {
  const seen: any[] = [];
  { const q = 1; seen.push(q + 1); }
  { try { seen.push(q + 1); } catch (e: any) { seen.push(e.name); } const q = 2; seen.push(q); }
  { let q = 3; q += 1; seen.push(q); }
  return seen;
});
say('recursion', () => {
  const f = (n: number): any => {
    if (n === 0) return q;
    const q = n;
    return [q, f(n - 1)];
  };
  return f(2);
});
say('write', () => { const seen: any[] = []; try { q = 5; } catch (e: any) { seen.push(e.name); } let q: any = 1; seen.push(q); return seen; });
say('write after', () => { const seen: any[] = []; try { q = seen.push('v'); } catch (e: any) { seen.push(e.name); } let q: any = 1; seen.push(q); return seen; });
say('update', () => { q++; let q = 1; return q; });
say('compound', () => { q += 1; let q = 1; return q; });
say('pattern parameter', () => { const g = ({ a }: any) => [a, 1]; const h = ([b]: any) => b + 1; return [g({ a: 5 }), h([6])]; });
say('run after', () => { const f = () => q + 1; const q = 3; return f(); });

export function probe(): string {
  return lines.join('\n');
}
