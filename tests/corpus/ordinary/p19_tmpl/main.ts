type Node = { t: 'text'; v: string } | { t: 'var'; path: string[]; filters: string[] } | { t: 'each' | 'if'; path: string[]; body: Node[] };
const TAG = /\{\{\s*([#/]?)\s*([^}]*?)\s*\}\}/g;
class Template {
  static filters = new Map<string, (v: any) => any>([
    ['up', (v) => String(v).toUpperCase()],
    ['len', (v) => v?.length],
    ['json', (v) => JSON.stringify(v)],
    ['esc', (v) => String(v).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c as '&']!)],
  ]);
  tree: Node[];
  constructor(src: string) { this.tree = this.#compile(src); }
  #compile(src: string): Node[] {
    const root: Node[] = [];
    const stack: { kind: string; body: Node[] }[] = [{ kind: '', body: root }];
    let last = 0;
    for (const m of src.matchAll(TAG)) {
      const top = stack[stack.length - 1];
      if (m.index > last) top.body.push({ t: 'text', v: src.slice(last, m.index) });
      last = m.index + m[0].length;
      const [, mark, expr] = m;
      if (mark === '#') {
        const [kind, path] = expr.split(/\s+/);
        const body: Node[] = [];
        top.body.push({ t: kind as 'each', path: path.split('.'), body });
        stack.push({ kind, body });
      } else if (mark === '/') {
        if (stack.pop()!.kind !== expr) throw new SyntaxError(`unbalanced ${expr}`);
      } else {
        const [name, ...filters] = expr.split('|').map((s) => s.trim());
        top.body.push({ t: 'var', path: name.split('.'), filters });
      }
    }
    if (stack.length > 1) throw new SyntaxError('unclosed ' + stack.pop()!.kind);
    root.push({ t: 'text', v: src.slice(last) });
    return root;
  }
  render(ctx: any, nodes: Node[] = this.tree): string {
    return nodes.map((n) => {
      if (n.t === 'text') return n.v;
      const value = n.path.reduce((o, k) => (k === '.' || k === '' ? o : o?.[k]), ctx);
      switch (n.t) {
        case 'var': return n.filters.reduce((v, f) => Template.filters.get(f)!(v), value) ?? '';
        case 'if': return value ? this.render(ctx, n.body) : '';
        default: return (value || []).map((item: any, i: number) => this.render({ ...ctx, item, i }, n.body)).join('');
      }
    }).join('');
  }
}
export function probe() {
  const t = new Template('<ul>{{#each users}}<li>{{ i }}:{{ item.name | up }}{{#if item.admin}}*{{/if}}{{#each item.tags}}[{{item}}]{{/each}}</li>{{/each}}</ul> {{title|esc}} {{ users | len }} {{missing.deep}}|{{n}}|{{z}}|{{f}}|{{o}}|{{a}}|{{a|json}}');
  const data = { title: '<"a&b">', users: [{ name: 'ann', admin: true, tags: ['x', 'y'] }, { name: 'bo', admin: 0, tags: [] }], n: null, z: 0, f: false, o: { k: 1 }, a: [1, [2, 3], null] };
  const out: unknown[] = [t.render(data), t.render({}), t.tree.length];
  for (const bad of ['{{#if a}}', '{{/if}}', '{{#if a}}{{/each}}', '{{x|nope}}', '{{ a.b }}']) {
    try { out.push(new Template(bad).render({ x: 1 })); }
    catch (e: any) { out.push(e.name, e.message.length > 0); }
  }
  return JSON.stringify(out);
}
