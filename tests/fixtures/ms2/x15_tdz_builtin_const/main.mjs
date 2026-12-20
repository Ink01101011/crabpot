function h() { try { return typeof sum; } catch (e) { return e.name; } }
const s = h();
export const sum = 6;
export function probe() { return [s, h()].join(','); }
