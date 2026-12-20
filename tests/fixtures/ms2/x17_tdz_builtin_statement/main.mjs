const out = [];
try { out.push(typeof open); } catch (e) { out.push(e.name); }
export let open = 1;
out.push(typeof open);
export function probe() { return out.join(','); }
