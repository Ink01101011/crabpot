const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
class N { constructor(v) { this.v = v } fresh() { return new this.constructor() } static of() { return new this() } }
class M extends N {}
export function probe() { return show(new N(1).fresh().v, N.of().v, M.of().v, new M(2).fresh() instanceof M) }
