class Base { hi() { return 'hi'; } }
const Alias: typeof Base = Base;
class C extends Alias { }
export function probe() { return [new C().hi(), new C() instanceof Base].join('|'); }
