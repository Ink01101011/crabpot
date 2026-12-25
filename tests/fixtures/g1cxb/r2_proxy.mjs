export function probe() { const a = [1]; a.tag = 3; const p = new Proxy(a, {}); p.more = 4; return JSON.stringify([p.tag, "tag" in p, a.more, Object.keys(p)]); }
