const V: any = new RangeError('r');
V.name = 'Custom';
export class X extends V { }
export function probe() { return 'made'; }
