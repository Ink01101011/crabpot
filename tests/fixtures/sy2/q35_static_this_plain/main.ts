class K { static make() { return new this(); } static who() { return this === K; } }
class L extends K {}
export function probe() { return [K.make() instanceof K, L.make() instanceof L, K.who(), L.who()].join('|'); }
