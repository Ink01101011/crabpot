// Every code point's `toUpperCase()`: for each block of 4096 with a change, how many change and a sum over the answers.
export function probe() {
  const out = [];
  for (let block = 0; block < 0x110; block++) {
    let changed = 0, sum = 0;
    for (let c = block * 4096; c < (block + 1) * 4096; c++) {
      const s = String.fromCodePoint(c), u = s.toUpperCase();
      if (u === s) continue;
      changed++;
      sum = (sum * 31 + c) % 1000003;
      for (const x of u) sum = (sum * 31 + x.codePointAt(0)) % 1000003;
    }
    if (changed) out.push(block.toString(16) + ':' + changed + ':' + sum);
  }
  return out.join(' ');
}
