export const key = Symbol.split;
export const found = { [Symbol.search]: () => 'found' };
export const cut = s => s.split(',').length + 1;
