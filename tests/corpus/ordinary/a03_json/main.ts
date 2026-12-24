class Vec {
  x: number; y: number;
  constructor(x = 0, y = 0) { this.x = x; this.y = y; }
  add(o: Vec) { return new Vec(this.x + o.x, this.y + o.y); }
  toJSON(key: string) { return key ? `${key}(${this.x},${this.y})` : [this.x, this.y]; }
}
class Doc {
  version = 1;
  meta: { tags: string[]; when?: Date; nothing?: null; skip?: undefined } = { tags: [] };
  points: Vec[] = [];
  #secret = 's';
  get size() { return this.points.length; }
  reveal() { return this.#secret; }
}
function clone<T>(v: T): T { return JSON.parse(JSON.stringify(v)); }
export function probe() {
  const d = new Doc();
  const tags = d.meta.tags;
  tags.push('a', 'b');
  d.points.push(new Vec(1, 2), new Vec(), new Vec(-0, 1e21));
  d.meta.when = new Date(Date.UTC(2026, 11, 24, 17, 0, 0, 5));
  d.meta.nothing = null;
  d.meta.skip = undefined;
  const out: unknown[] = [JSON.stringify(d), JSON.stringify(d.points[0]), JSON.stringify(d, null, 2), JSON.stringify(d, ['version', 'meta', 'tags'], '\t')];
  out.push(JSON.stringify(d, (k, v) => (typeof v === 'number' ? v * 2 : v)));
  const c = clone(d);
  tags.push('c');
  out.push(c.meta.tags, d.meta.tags, typeof c.meta.when, c.size ?? 'no getter', Object.keys(c), d.size, d.reveal());
  const parsed = JSON.parse('{"a":[1,{"b":"\\u0e0a\\ud83d\\ude00"}],"__proto__x":1,"n":-0,"big":1e400,"dup":1,"dup":2}', (k, v) => (k === 'b' ? v.length : v));
  out.push(parsed, Object.is(parsed.n, -0), parsed.big === Infinity, String(parsed.big));
  for (const bad of ['{a:1}', '[1,]', '', 'tru', '"\n"']) {
    try { JSON.parse(bad); out.push('parsed'); } catch (e) { out.push((e as Error).name); }
  }
  out.push(JSON.stringify([undefined, () => 1, NaN, -Infinity, new Map([[1, 2]]), new Set([1])]), JSON.stringify(undefined) === undefined, JSON.stringify('\u2028\ud800'));
  return JSON.stringify(out);
}
