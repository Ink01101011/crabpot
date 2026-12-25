export function probe() { return Symbol.for('nodejs.util.inspect.custom') in Buffer.from('ab'); }
