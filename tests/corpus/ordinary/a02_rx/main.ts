class Router {
  routes: { re: RegExp; keys: string[]; name: string }[] = [];
  add(pattern: string, name: string) {
    const keys: string[] = [];
    const src = pattern.replace(/:(\w+)/g, (_, k: string) => { keys.push(k); return '([^/]+)'; }).replace(/\*/g, '.*');
    this.routes.push({ re: new RegExp(`^${src}$`, 'i'), keys, name });
    return this;
  }
  match(url: string) {
    const [path, query = ''] = url.split('?');
    for (const { re, keys, name } of this.routes) {
      const m = re.exec(path);
      if (m) {
        const params = Object.fromEntries(keys.map((k, i) => [k, m[i + 1]]));
        const q: Record<string, string[]> = {};
        for (const pair of query.split('&').filter(Boolean)) {
          const [k, v = ''] = pair.split('=');
          (q[decodeURIComponent(k)] ??= []).push(decodeURIComponent(v.replace(/\+/g, ' ')));
        }
        return { name, params, q };
      }
    }
    return null;
  }
}
export function probe() {
  const r = new Router().add('/users/:id', 'user').add('/users/:id/posts/:post', 'post').add('/static/*', 'static').add('/', 'root');
  const out: unknown[] = ['/users/42', '/USERS/x?a=1&a=2&b=%20+c', '/users/1/posts/2', '/static/a/b.js', '/', '/nope', '/users/'].map((u) => r.match(u));
  const g = /o/g;
  out.push(g.test('foo'), g.lastIndex, g.test('foo'), g.lastIndex, g.test('foo'), g.lastIndex);
  const sticky = /\d+/y;
  sticky.lastIndex = 2;
  out.push(sticky.exec('ab123cd')?.[0], sticky.lastIndex, sticky.exec('ab123cd'));
  const re = /(\d+)-(\d+)/g;
  const text = '1-2, 30-40, x, 5-6';
  let m;
  while ((m = re.exec(text))) out.push(`${m.index}:${+m[1] + +m[2]}:${re.lastIndex}`);
  out.push(text.match(re), text.replace(re, '$2-$1'), text.split(/,\s*/), text.search(/x/), [...text.matchAll(re)].length, re.source, re.flags, String(re));
  out.push('aAbB'.replace(/a/gi, (c, offset: number) => c + offset), 'x.y*z'.split('.'), /^.$/.test('😀'), /^.$/u.test('😀'), 'tab\there'.split(/\s/));
  return JSON.stringify(out);
}
