class Base { }
const V: any = new Base();
export class X extends V { }
export function probe() { return 'no'; }
