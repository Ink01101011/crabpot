export function probe() { const s: any = [1, 2, 3]; const tg: any = { set 0(v: any) { s[1] = 99; }, 1: 0 }; Object.assign(tg, s); return JSON.stringify([tg[1], tg[2]]); }
