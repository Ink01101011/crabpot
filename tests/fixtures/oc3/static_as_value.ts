class K { static go(x: any, y?: any) { return ['s', x]; } go(x: any) { return ['i', x]; } static a = 1; }
class L { static go(x: any) { return x; } static a = 1; }
export function probe(): string { const f = K.go; const o: any = K; const ks: any[] = []; for (const k in o) ks.push(k);
return JSON.stringify([Object.keys(K), 'go' in K, typeof K.go, K.go === f, f(1), [1, 2].map((x) => K.go(x)), ks, (K.go as any).name, K.go?.(3), (K as any).nope === undefined]); }
