function t() { return typeof this; }
export function probe() { return [[1].map(t)[0], [1].map(t, 5)[0], [1].map(t, 's')[0], t.call(true)].join(','); }
