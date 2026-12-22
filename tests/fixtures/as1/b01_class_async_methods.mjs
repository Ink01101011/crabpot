const log = (...a) => console.log(a.map((x) => typeof x === 'string' ? x : show(x)).join(' '));
function show(x) {
  if (x instanceof Error) return `${x.name}: ${x.message}`;
  if (typeof x === 'function') return `[function ${x.name}]`;
  if (x === undefined) return 'undefined';
  if (x instanceof Promise) return '[promise]';
  try { return JSON.stringify(x); } catch (e) { return String(x); }
}
class Store {
  constructor(name) { this.name = name; this.items = []; }
  async add(x) { log(this.name, 'add start', x); await null; this.items.push(x); log(this.name, 'add done', x); return this.items.length; }
  async addTwo(a, b) { const n1 = await this.add(a); const n2 = await this.add(b); return [n1, n2]; }
}
log('sync end');
