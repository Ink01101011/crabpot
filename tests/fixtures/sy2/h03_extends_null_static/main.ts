const t = (f: () => unknown) => { try { return String(f()); } catch (e) { return (e as Error).constructor.name + ': ' + (e as Error).message; } };
class N extends null { static tag = 'n'; static hi() { return 'hi'; } }
export function probe() { return [typeof N, N.tag, N.hi(), t(() => new N())].join('|'); }
