export function probe() {
  const s: any = [1, 2, 3]; const tg: any = { set 0(v: any) { s[1] = 99; }, 1: 0 }; Object.assign(tg, s);
  const cut: any = [1, 2, 3]; const seen: any = { set 0(v: any) { cut.length = 1; } }; Object.assign(seen, cut);
  const src: any = { a: 1, b: 2 }; const del: any = { set a(v: any) { delete src.b; } }; Object.assign(del, src);
  return JSON.stringify([tg[1], tg[2], Object.keys(seen), Object.keys(del)]);
}
