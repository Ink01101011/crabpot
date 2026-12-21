function h() { try { return typeof ｓｕｍ; } catch (e) { return e.name; } }
const s = h();
export let ｓｕｍ = 6;
export function probe() { return [s, h()].join(','); }
