class K { static fld(x: any) { return ['s', x]; } fld = 7; static g2(x: any) { return ['s2', x]; } get g2() { return 'g'; } static late(x: any) { return ['l', x]; } late?: any; static dec(x: any) { return x; } declare dec: any; }
export function rd(o: any) { return [o.late, o.dec, o.fld, o.g2].map((x: any) => x === undefined ? 'u' : x); }
export function probe(): string { const k: any = new K(); return JSON.stringify([K.fld(1), K.g2(2), K.late(3), rd(k), K.dec(4)]); }
