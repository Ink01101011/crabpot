class A { go(x: any) { return ['Ai', x]; } }
export function probe(): string { class B extends A { static go(x: any) { return ['Bs', x]; } } class C { static go(x: any) { return ['Cs', x]; } } const o: any = [B, new B(), C]; return JSON.stringify([B.go(3), new B().go(4), C.go(5), o.map((r: any) => r.go(9))]); }
