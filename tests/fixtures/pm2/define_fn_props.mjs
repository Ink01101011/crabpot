function f() { return 1; }
Object.defineProperty(f, 'init', { value: (x) => x + 1 });
Object.defineProperty(f, 'tag', { value: 'T', enumerable: true });
export function probe() { return [f.init(1), f.tag, JSON.stringify(Object.keys(f)), 'init' in f].join('|'); }
