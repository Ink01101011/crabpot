class E extends Error { toString() { return 'E:' + super.toString(); } describe() { return [super.name, super.message === '', this.message].join(','); } }
class F extends E { }
export function probe() { return [new E('m').toString(), new E('m').describe(), String(new F('x'))].join('|'); }
