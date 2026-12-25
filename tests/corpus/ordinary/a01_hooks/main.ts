type Hook = (v: number) => number;
class Plugin {
  calls: number[] = [];
  name: string; weight: number;
  constructor(name: string, weight: number) { this.name = name; this.weight = weight; }
  apply(v: number) { this.calls.push(v); return v * this.weight; }
}
class Host {
  hooks: Hook[] = [];
  plugins: Plugin[] = [];
  register(p: Plugin) { this.plugins.push(p); this.hooks.push((v) => p.apply(v)); return this; }
  run(v: number) { return this.hooks.reduce((acc, h) => h(acc), v); }
  get names() { return this.plugins.map(({ name }) => name).join('+'); }
}
function counters() {
  const fs: (() => number)[] = [];
  for (let i = 0; i < 4; i++) { let n = i * 10; fs.push(() => ++n + i); }
  let j = 0;
  while (j < 3) { const k = j; fs.push(() => k * 100 + j); j++; }
  for (const x of [7, 8]) fs.push(() => x);
  return fs;
}
export function probe() {
  const host = new Host();
  let p = new Plugin('a', 2);
  host.register(p);
  p = new Plugin('b', 3);
  host.register(p);
  const snapshot = host.plugins;
  host.register(new Plugin('c', 5));
  const out: unknown[] = [host.run(1), host.run(2), host.names, snapshot.length, snapshot.map((x) => x.calls)];
  const fs = counters();
  out.push(fs.map((f) => f()), fs.map((f) => f()));
  const hosts = [new Host(), new Host()];
  hosts.forEach((h, i) => { for (let w = 0; w <= i; w++) h.register(new Plugin('p' + w, w + 2)); });
  out.push(hosts.map((h) => h.run(10)), hosts.map((h) => h.names));
  outer: for (let a = 0; ; a++) {
    switch (a % 4) {
      case 0: out.push('zero');
      case 1: out.push('one-ish'); break;
      case 3: break outer;
      default: continue outer;
    }
  }
  return JSON.stringify(out);
}
