// The item of a `push` on a frozen array: a name in its dead zone throws before the array is tested.
const lines: string[] = [];
const xs: any[] = [];
Object.freeze(xs);
function say(name: string, f: () => any): void {
  try {
    lines.push(`${name}: ${JSON.stringify(f())}`);
  } catch (e: any) {
    lines.push(`${name}: ${e.name}`);
  }
}

function bare(): void { xs.push(late); }
function list(): void { xs.push([late]); }
function many(): void { xs.push(1, { late }); }
const arrow = () => { xs.push(late + 1); };
const holder = { m() { xs.push(late === 'a'); } };
function ofClass(): void { xs.push([Late]); }
function alias(): void { xs.push([N]); }
function loop(ys: any): void { for (let i = 0; i < 2; i++) ys.push(late); }
function had(): any { return words.includes(word); }
function order(): any { return made().includes(word); }
function made(): string[] { lines.push('made'); return ['a']; }
function filled(n: any): any { return new Array(n).fill([late]); }
function all(when: string): void {
  say(when + ' bare', bare);
  say(when + ' list', list);
  say(when + ' many', many);
  say(when + ' arrow', arrow);
  say(when + ' method', () => holder.m());
  say(when + ' class', ofClass);
  say(when + ' alias', alias);
  say(when + ' loop', () => loop(xs));
  say(when + ' includes', had);
  say(when + ' includes order', order);
  say(when + ' filled', () => filled(-1));
}
all('before');
const late = [1].length;
class Late { }
const N = Number;
const word = 'a';
const words = ['a'];
all('after');

say('object', () => { xs.push({ q }); const q = 1; });
say('two', () => { xs.push(1, [q]); const q = 1; });
say('plus', () => { xs.push(q + 1); let q: any = 1; });
say('length', () => { xs.push(q.length); const q = [1]; });
say('class', () => { xs.push([K]); class K { } });
say('void', () => { xs.push(void q); const q = 1; });
say('in a loop', () => {
  const seen: any[] = [];
  for (let i = 0; i < 2; i++) {
    try { xs.push([q]); } catch (e: any) { seen.push(e.name); }
    const q = i;
    try { xs.push([q]); } catch (e: any) { seen.push(e.name); }
  }
  return seen;
});
say('bound', () => { const q = 1; xs.push([q]); });
say('receiver', () => {
  const seen: any[] = [];
  const item = () => { seen.push('item'); return 1; };
  try { q.push(item()); } catch (e: any) { seen.push(e.name); }
  const q: any[] = [];
  return seen;
});

export function probe(): string {
  return lines.join('\n');
}
