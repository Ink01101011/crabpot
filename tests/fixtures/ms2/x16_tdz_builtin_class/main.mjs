function h() { try { return typeof Warning; } catch (e) { return e.name; } }
const s = h();
export class Warning { }
export function probe() { return [s, h()].join(','); }
