class I { map(x: any) { return ['I', x]; } }
export function a(o: any) { return o.map(function (this: any, x: any) { return [this.k, x]; }, { k: 5 }); }
export function probe(): string { return JSON.stringify([new I().map(1), a([1])]); }
