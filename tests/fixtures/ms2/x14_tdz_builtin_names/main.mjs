function h() {
  const out = [];
  try { out.push(typeof min); } catch (e) { out.push(e.name); }
  try { out.push(typeof abs); } catch (e) { out.push(e.name); }
  try { out.push(typeof sorted); } catch (e) { out.push(e.name); }
  try { out.push(typeof format); } catch (e) { out.push(e.name); }
  return out.join('/');
}
const s = h();
export let min = 1;
export let abs = 2;
export let sorted = 3;
export let format = 4;
export function probe() { return [s, h()].join(','); }
