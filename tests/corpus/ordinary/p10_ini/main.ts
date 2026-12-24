const SECTION = /^\[(?<name>[^\]]+)\]$/;
const PAIR = /^(?<key>[\w.]+)\s*[=:]\s*(?<value>.*?)\s*(?:[;#].*)?$/;
type Value = string | number | boolean | null | Value[];
interface Tree { [k: string]: Value | Tree }
class Ini {
  tree: Tree = {};
  errors: string[] = [];
  static coerce(raw: string): Value {
    if (/^-?\d+$/.test(raw)) return +raw;
    if (/^(true|false)$/i.test(raw)) return raw.toLowerCase() === 'true';
    if (raw === 'null' || raw === '') return null;
    if (raw.includes(',')) return raw.split(/\s*,\s*/).map(Ini.coerce);
    return raw.replace(/^(["'])(.*)\1$/, '$2');
  }
  parse(text: string): this {
    let cursor = this.tree;
    for (const [i, raw] of text.split(/\r?\n/).entries()) {
      const line = raw.trim();
      if (!line || /^[;#]/.test(line)) continue;
      let m: RegExpMatchArray | null;
      if ((m = line.match(SECTION))) {
        cursor = this.tree;
        for (const part of m.groups!.name.split('.')) cursor = (cursor[part] ??= {}) as Tree;
      } else if ((m = line.match(PAIR))) {
        const { key, value } = m.groups!;
        const path = key.split('.');
        const leaf = path.pop()!;
        const target = path.reduce((o, k) => (o[k] ||= {}) as Tree, cursor);
        target[leaf] = Ini.coerce(value);
      } else this.errors.push(`line ${i + 1}: ${JSON.stringify(line)}`);
    }
    return this;
  }
  get(path: string, fallback: unknown = undefined): any {
    let cur: any = this.tree;
    for (const p of path.split('.')) {
      if (cur === null || typeof cur !== 'object' || !(p in cur)) return fallback;
      cur = cur[p];
    }
    return cur;
  }
  stringify(tree: Tree = this.tree, prefix = ''): string[] {
    return Object.entries(tree).flatMap(([k, v]) => v && typeof v === 'object' && !Array.isArray(v)
      ? this.stringify(v, `${prefix}${k}.`)
      : [`${prefix}${k}=${Array.isArray(v) ? v.join(',') : v}`]);
  }
}
export function probe() {
  const text = `; top\nname = "demo" # c\ndebug=TRUE\n[server.http]\r\nport: 8080\nhosts = a, b,c\nempty =\n[server]\nlimits.max = -5\nlimits.min=07\n???\n[constructor]\nvalue=1\n`;
  const ini = new Ini().parse(text);
  const server = ini.get('server');
  const before = JSON.stringify(server);
  ini.parse('[server.http]\nport=1');
  return JSON.stringify([ini.tree, ini.errors, before, server.http.port, ini.get('server.limits.min'), ini.get('nope.x', 'dflt'), ini.get('name.length', 3),
    ini.get('server.http.hosts.1'), 'toString' in ini.tree, Object.hasOwn(ini.tree, 'server'), ini.stringify(), structuredClone(ini.tree)]);
}
