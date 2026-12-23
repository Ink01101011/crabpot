function F() {}
export function probe() { return [1 instanceof F, 'x' instanceof F, null instanceof F, undefined instanceof F, true instanceof F].join('|'); }
