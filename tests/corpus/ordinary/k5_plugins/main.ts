import Upper, * as upper from './plugins/upper.ts';
import Reverse, { name as rname } from './plugins/reverse.ts';
class Chain {
  steps: { name: string; run(s: string): string }[] = [];
  use(name: string, p: { run(s: string): string }) { this.steps.push({ name, run: (s) => p.run(s) }); return this; }
  exec(s: string) { return this.steps.reduce((a, { name, run }) => `${run(a)}<${name}`, s); }
}
export async function probe() {
  const c = new Chain().use(upper.name, new Upper()).use(rname, new Reverse());
  const lazy = await import('./plugins/reverse.ts');
  return JSON.stringify([c.exec('abc'), Object.keys(upper), lazy.name, new lazy.default().run('xy'), lazy.default === Reverse, Reverse.name, Upper.name]);
}
