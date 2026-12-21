function h() { try { return typeof sum; } catch (e) { return e.name; } }
const s = h();
export const sum = (a, b) => a + b;
export function probe() { return [s, h()].join(','); }
