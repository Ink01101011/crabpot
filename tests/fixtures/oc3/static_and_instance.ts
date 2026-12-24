class K { static go(x: any) { return ['s', x]; } go(x: any) { return ['i', x]; } static zip() { return 's'; } zip() { return 'i'; } both() { return [this.go(1), K.go(2)]; } static both() { return [this.go(3), new K().go(4)]; } }
export function call(o: any, x: any) { return o.go(x); }
export function probe(): string { const k = new K(); return JSON.stringify([k.go(1), K.go(1), k.zip(), K.zip(), k.both(), K.both(), call(k, 5), call(K, 6), (K as any)['go'](7), (k as any)['go'](8)]); }
