class K {}
Object.defineProperty(K, 'name', { value: 'Other' });
export function probe() { return [K.name].join('|'); }
