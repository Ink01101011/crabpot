export function probe() { const d = new Date(0); Object.defineProperty(d, 'length', { value: 3 }); return d.length; }
