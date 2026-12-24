interface Option { name: string; alias?: string; type: 'string' | 'boolean' | 'number'; fallback?: unknown }
class Command {
  options: Option[] = [];
  subs = new Map<string, Command>();
  name: string; run: (args: Record<string, unknown>, rest: string[]) => string;
  constructor(name: string, run: Command['run'] = () => `help ${name}`) { this.name = name; this.run = run; }
  option(spec: string, type: Option['type'] = 'boolean', fallback?: unknown): this {
    const m = /^(?:-(?<alias>\w), )?--(?<name>[\w-]+)$/.exec(spec);
    if (!m) throw new SyntaxError(`bad spec ${JSON.stringify(spec)}`);
    const { alias, name } = m.groups!;
    this.options.push({ name, alias, type, ...(fallback !== undefined && { fallback }) });
    return this;
  }
  command(name: string, run: Command['run']): Command {
    const c = new Command(`${this.name} ${name}`, run);
    this.subs.set(name, c);
    return c;
  }
  parse(argv: string[]): string {
    const [first, ...tail] = argv;
    if (this.subs.has(first)) return this.subs.get(first)!.parse(tail);
    const args: Record<string, any> = {};
    for (const { name, fallback } of this.options) if (fallback !== undefined) args[camel(name)] = fallback;
    const rest: string[] = [];
    for (let i = 0; i < argv.length; i++) {
      const a = argv[i];
      if (a === '--') { rest.push(...argv.slice(i + 1)); break; }
      if (!a.startsWith('-')) { rest.push(a); continue; }
      const [flag, inline] = a.split(/=(.*)/s);
      const opt = this.options.find((o) => flag === `--${o.name}` || flag === '-' + o.alias);
      if (!opt) throw new Error(`unknown option ${flag} for '${this.name}'`);
      const key = camel(opt.name);
      if (opt.type === 'boolean') args[key] = inline !== 'false';
      else {
        const raw = inline ?? argv[++i];
        if (raw === undefined) throw new Error(`${flag} needs a value`);
        args[key] = opt.type === 'number' ? Number(raw) : raw;
      }
    }
    return this.run(args, rest);
  }
}
const camel = (s: string) => s.replace(/-(\w)/g, (_, c: string) => c.toUpperCase());
export function probe() {
  const root = new Command('tool').option('-v, --verbose').option('--retry-count', 'number', 3);
  const show = (a: Record<string, unknown>, r: string[]) => `${JSON.stringify(a)} ${r.join(',')}`;
  root.run = show;
  const build = root.command('build', (a, r) => 'build ' + show(a, r)).option('-o, --out-dir', 'string', 'dist').option('--watch');
  build.command('docs', (a, r) => 'docs ' + Object.entries(a).map(([k, v]) => k + ':' + typeof v).join(';') + r.length).option('-n, --num', 'number');
  const out: string[] = [];
  for (const line of ['-v x y', '--retry-count=7 -- -v', 'build --watch -o out a', 'build --out-dir=a=b', 'build --watch=false', 'build docs -n 0x10 z', 'build docs --num abc', '--nope', 'build -o', '', 'help']) {
    try { out.push(root.parse(line.split(' ').filter(Boolean))); }
    catch (e) { out.push(`${(e as Error).name}|${(e as Error).message}`); }
  }
  try { root.option('bad'); } catch (e) { out.push(String(e), String(e instanceof SyntaxError)); }
  return JSON.stringify(out);
}
