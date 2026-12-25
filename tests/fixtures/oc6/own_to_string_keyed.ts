const er = (f: any) => { try { return f(); } catch (e: any) { return e.name + ': ' + e.message; } };
const k = 'toString';
const a: any = { 'toString': 1 }, b: any = { ['toString']: 2 }, c: any = {}, d: any = { [k]: 3 }, e: any = {}, f: any = JSON.parse('{"toString":4,"x":1}');
c['toString'] = 5; Object.defineProperty(e, 'toString', { value: 6 });
const g: any = { get toString() { return 7; } }, h: any = {}; Reflect.set(h, 'toString', 8);
const w: any = { o: a, f: () => a };
function probe(): any {
  return [er(() => a.toString()), er(() => b.toString()), er(() => c.toString()), er(() => d.toString()), er(() => e.toString()), er(() => f.toString()), er(() => g.toString()), er(() => h.toString()), er(() => w?.o.toString()), er(() => w.f().toString()), er(() => w['o'].toString()), er(() => a?.toString()), er(() => Object.assign({}, a).toString()), er(() => ({ ...a }).toString()), er(() => a.toString(1, 2)), er(() => (a as any)!.toString())].join('\n');
}
console.log(probe());
