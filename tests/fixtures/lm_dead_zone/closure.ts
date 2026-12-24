// A local read, or written, by a function that runs before the local's declaration has.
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

// Each `probe` runs before the declaration and after it.
function both(name: string, f: () => any): void {
  say(name, f);
}

function reads(): void {
  const arrow = () => q;
  const inner = () => { const h = () => [q + 1]; return h(); };
  const mapped = () => [1, 2].map((v) => v + q);
  const byDefault = (a = q) => a;
  const o: any = { m() { return q; }, get g() { return [q]; } };
  class K { x: any = q; static s(): any { return q; } }
  const table: any = { arrow, inner, mapped, byDefault, m: () => o.m(), g: () => o.g, field: () => new K().x, s: () => K.s(), type: () => typeof q };
  for (const k of Object.keys(table)) both('early ' + k, table[k]);
  const q: any = 5;
  for (const k of Object.keys(table)) both('late ' + k, table[k]);
}
reads();

function writes(): void {
  const log: string[] = [];
  const ef = (v: any): any => { log.push('value'); return v; };
  const table: any = {
    set: () => { n = ef(7); return n; },
    value: () => { const w = (n = 8); return w; },
    add: () => { n += ef(1); return n; },
    post: () => n++,
    up: () => { n++; return n; },
    or: () => { n ||= ef(3); return n; },
    list: () => { [n] = [4]; return n; },
  };
  for (const k of Object.keys(table)) both('early write ' + k, table[k]);
  say('evaluated', () => log.splice(0));
  let n: any = 1;
  for (const k of Object.keys(table)) both('late write ' + k, table[k]);
  say('evaluated', () => [log, n]);
}
writes();

function classes(): void {
  say('static', () => { class K { static x: any = q; } return K.x; });
  say('extends', () => { class K extends B { } return new K().x; });
  const make = () => new B().x;
  const isa = (v: any) => v instanceof B;
  say('early new', make);
  say('early instanceof', () => isa(1));
  const q = 4;
  class B { x = 1; }
  say('static', () => { class K { static x: any = q; } return K.x; });
  say('extends', () => { class K extends B { } return new K().x; });
  say('new', make);
  say('instanceof', () => [isa(1), isa(new B())]);
}
classes();

// Many instances of one name: recursion, and a value that asks for its own name.
function down(n: number): void {
  const g = () => q;
  if (n > 0) down(n - 1);
  say('down ' + n, g);
  const q = n * 10;
  say('down ' + n, g);
}
down(2);
function own(): any {
  const run = (f: any): any => { try { return f(); } catch (e: any) { return e.name; } };
  const q: any = [run(() => q)];
  return q;
}
say('own value', own);
const q = 'module';
function shadowed(): void {
  const g = () => q;
  say('shadows a module name', g);
  const q = 'local';
  say('shadows a module name', g);
}
shadowed();

export function probe(): string {
  return lines.join('\n');
}
