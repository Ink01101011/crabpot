class R { static go(x: any) { return 1; } static go2 = (x: any) => ['f', x]; go2(x: any) { return ['m', x]; } }
class S1 extends R { static go(x: any) { return super.go(x) + 1; } static r() { return super.go(1); } static get acc() { return 4; } acc(x: any) { return x; } }
class S2 extends S1 { static r2() { return [super.go(1), super.r(), super.acc, super.go2(3)]; } go(x: any) { return 'i' + x; } }
export function probe(): string { return JSON.stringify([S1.go(1), S1.r(), S2.r2(), S2.go(1), new S2().go(2), R.go2(1), new R().go2(2), S1.acc, new S1().acc(3), S2.go === S1.go, Object.keys(S1), 'go' in S2]); }
