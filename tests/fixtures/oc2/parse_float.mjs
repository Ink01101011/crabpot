export function probe() {
  const out = ['1.5kg', ' .25', '-0', '1e1000', '0x10', ''].map((s) => Number.parseFloat(s));
  let total = 0;
  for (const s of ['1.5', '2', 'x']) { const n = Number.parseFloat(s); if (n === n) total += n; else total += 100; }
  return [...out.map((n) => (Object.is(n, -0) ? '-0' : String(n))), total, Number.parseFloat === parseFloat].join('|');
}
