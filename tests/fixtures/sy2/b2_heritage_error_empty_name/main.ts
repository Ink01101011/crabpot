const V: any = new Error('only message');
V.name = '';
export class X extends V { }
export function probe() { return 'made'; }
