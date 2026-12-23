// J105-LM8b: every way the compiler accepts to make an object with own methods of builtins' names, or a BigInt.
// literal
function make0(): any {
  const o: any = { split: ((..._a: any[]) => 'abc'), includes: ((..._a: any[]) => ''), has: ((..._a: any[]) => 0), toFixed: ((..._a: any[]) => 7), toString: ((..._a: any[]) => 'ts'), keys: ((..._a: any[]) => 'pq'), values: ((..._a: any[]) => 'rs'), entries: ((..._a: any[]) => 'tu'), delete: ((..._a: any[]) => 'no') };
  return o;
}
// method
function make1(): any {
  const o: any = { split(..._a: any[]): any { return 'abc'; }, includes(..._a: any[]): any { return ''; }, has(..._a: any[]): any { return 0; }, toFixed(..._a: any[]): any { return 7; }, toString(..._a: any[]): any { return 'ts'; }, keys(..._a: any[]): any { return 'pq'; }, values(..._a: any[]): any { return 'rs'; }, entries(..._a: any[]): any { return 'tu'; }, delete(..._a: any[]): any { return 'no'; } };
  return o;
}
// dot-write
function make2(): any {
  const o: any = {};
  o.split = ((..._a: any[]) => 'abc');
  o.includes = ((..._a: any[]) => '');
  o.has = ((..._a: any[]) => 0);
  o.toFixed = ((..._a: any[]) => 7);
  o.toString = ((..._a: any[]) => 'ts');
  o.keys = ((..._a: any[]) => 'pq');
  o.values = ((..._a: any[]) => 'rs');
  o.entries = ((..._a: any[]) => 'tu');
  o.delete = ((..._a: any[]) => 'no');
  return o;
}
// const-key
function make3(): any {
  const o: any = {};
  const k_split = 'split'; o[k_split] = ((..._a: any[]) => 'abc');
  const k_includes = 'includes'; o[k_includes] = ((..._a: any[]) => '');
  const k_has = 'has'; o[k_has] = ((..._a: any[]) => 0);
  const k_toFixed = 'toFixed'; o[k_toFixed] = ((..._a: any[]) => 7);
  const k_toString = 'toString'; o[k_toString] = ((..._a: any[]) => 'ts');
  const k_keys = 'keys'; o[k_keys] = ((..._a: any[]) => 'pq');
  const k_values = 'values'; o[k_values] = ((..._a: any[]) => 'rs');
  const k_entries = 'entries'; o[k_entries] = ((..._a: any[]) => 'tu');
  const k_delete = 'delete'; o[k_delete] = ((..._a: any[]) => 'no');
  return o;
}
// template-key
function make4(): any {
  const o: any = {};
  o[`split`] = ((..._a: any[]) => 'abc');
  o[`includes`] = ((..._a: any[]) => '');
  o[`has`] = ((..._a: any[]) => 0);
  o[`toFixed`] = ((..._a: any[]) => 7);
  o[`toString`] = ((..._a: any[]) => 'ts');
  o[`keys`] = ((..._a: any[]) => 'pq');
  o[`values`] = ((..._a: any[]) => 'rs');
  o[`entries`] = ((..._a: any[]) => 'tu');
  o[`delete`] = ((..._a: any[]) => 'no');
  return o;
}
// computed-write
function make5(): any {
  const o: any = {};
  const fs: any[] = [['split', ((..._a: any[]) => 'abc')], ['includes', ((..._a: any[]) => '')], ['has', ((..._a: any[]) => 0)], ['toFixed', ((..._a: any[]) => 7)], ['toString', ((..._a: any[]) => 'ts')], ['keys', ((..._a: any[]) => 'pq')], ['values', ((..._a: any[]) => 'rs')], ['entries', ((..._a: any[]) => 'tu')], ['delete', ((..._a: any[]) => 'no')]];
  for (const e of fs) { o[e[0]] = e[1]; }
  return o;
}
// computed-literal
function make6(): any {
  const j = (a: string, b: string): string => a + b;
  const o: any = { [j('sp', 'lit')]: ((..._a: any[]) => 'abc'), [j('in', 'cludes')]: ((..._a: any[]) => ''), [j('ha', 's')]: ((..._a: any[]) => 0), [j('to', 'Fixed')]: ((..._a: any[]) => 7), [j('to', 'String')]: ((..._a: any[]) => 'ts'), [j('ke', 'ys')]: ((..._a: any[]) => 'pq'), [j('va', 'lues')]: ((..._a: any[]) => 'rs'), [j('en', 'tries')]: ((..._a: any[]) => 'tu'), [j('de', 'lete')]: ((..._a: any[]) => 'no') };
  return o;
}
// assign
function make7(): any {
  const o: any = Object.assign({}, { split: ((..._a: any[]) => 'abc'), includes: ((..._a: any[]) => ''), has: ((..._a: any[]) => 0), toFixed: ((..._a: any[]) => 7), toString: ((..._a: any[]) => 'ts'), keys: ((..._a: any[]) => 'pq'), values: ((..._a: any[]) => 'rs'), entries: ((..._a: any[]) => 'tu'), delete: ((..._a: any[]) => 'no') });
  return o;
}
// spread
function make8(): any {
  const b: any = { split: ((..._a: any[]) => 'abc'), includes: ((..._a: any[]) => ''), has: ((..._a: any[]) => 0), toFixed: ((..._a: any[]) => 7), toString: ((..._a: any[]) => 'ts'), keys: ((..._a: any[]) => 'pq'), values: ((..._a: any[]) => 'rs'), entries: ((..._a: any[]) => 'tu'), delete: ((..._a: any[]) => 'no') };
  const o: any = { ...b };
  return o;
}
// fromEntries
function make9(): any {
  const o: any = Object.fromEntries([['split', ((..._a: any[]) => 'abc')], ['includes', ((..._a: any[]) => '')], ['has', ((..._a: any[]) => 0)], ['toFixed', ((..._a: any[]) => 7)], ['toString', ((..._a: any[]) => 'ts')], ['keys', ((..._a: any[]) => 'pq')], ['values', ((..._a: any[]) => 'rs')], ['entries', ((..._a: any[]) => 'tu')], ['delete', ((..._a: any[]) => 'no')]] as any);
  return o;
}
// defineProperty
function make10(): any {
  const o: any = {};
  Object.defineProperty(o, 'split', { value: ((..._a: any[]) => 'abc') });
  Object.defineProperty(o, 'includes', { value: ((..._a: any[]) => '') });
  Object.defineProperty(o, 'has', { value: ((..._a: any[]) => 0) });
  Object.defineProperty(o, 'toFixed', { value: ((..._a: any[]) => 7) });
  Object.defineProperty(o, 'toString', { value: ((..._a: any[]) => 'ts') });
  Object.defineProperty(o, 'keys', { value: ((..._a: any[]) => 'pq') });
  Object.defineProperty(o, 'values', { value: ((..._a: any[]) => 'rs') });
  Object.defineProperty(o, 'entries', { value: ((..._a: any[]) => 'tu') });
  Object.defineProperty(o, 'delete', { value: ((..._a: any[]) => 'no') });
  return o;
}
// defineProperties
function make11(): any {
  const o: any = {};
  Object.defineProperties(o, { split: { value: ((..._a: any[]) => 'abc') }, includes: { value: ((..._a: any[]) => '') }, has: { value: ((..._a: any[]) => 0) }, toFixed: { value: ((..._a: any[]) => 7) }, toString: { value: ((..._a: any[]) => 'ts') }, keys: { value: ((..._a: any[]) => 'pq') }, values: { value: ((..._a: any[]) => 'rs') }, entries: { value: ((..._a: any[]) => 'tu') }, delete: { value: ((..._a: any[]) => 'no') } });
  return o;
}
// reflect-set
function make12(): any {
  const o: any = {};
  Reflect.set(o, 'split', ((..._a: any[]) => 'abc'));
  Reflect.set(o, 'includes', ((..._a: any[]) => ''));
  Reflect.set(o, 'has', ((..._a: any[]) => 0));
  Reflect.set(o, 'toFixed', ((..._a: any[]) => 7));
  Reflect.set(o, 'toString', ((..._a: any[]) => 'ts'));
  Reflect.set(o, 'keys', ((..._a: any[]) => 'pq'));
  Reflect.set(o, 'values', ((..._a: any[]) => 'rs'));
  Reflect.set(o, 'entries', ((..._a: any[]) => 'tu'));
  Reflect.set(o, 'delete', ((..._a: any[]) => 'no'));
  return o;
}
// create
function make13(): any {
  const o: any = Object.create({ split: ((..._a: any[]) => 'abc'), includes: ((..._a: any[]) => ''), has: ((..._a: any[]) => 0), toFixed: ((..._a: any[]) => 7), toString: ((..._a: any[]) => 'ts'), keys: ((..._a: any[]) => 'pq'), values: ((..._a: any[]) => 'rs'), entries: ((..._a: any[]) => 'tu'), delete: ((..._a: any[]) => 'no') });
  return o;
}
// destructure
function make14(): any {
  const o: any = {};
  ({ a: o.split } = { a: ((..._a: any[]) => 'abc') } as any);
  ({ a: o.includes } = { a: ((..._a: any[]) => '') } as any);
  ({ a: o.has } = { a: ((..._a: any[]) => 0) } as any);
  ({ a: o.toFixed } = { a: ((..._a: any[]) => 7) } as any);
  ({ a: o.toString } = { a: ((..._a: any[]) => 'ts') } as any);
  ({ a: o.keys } = { a: ((..._a: any[]) => 'pq') } as any);
  ({ a: o.values } = { a: ((..._a: any[]) => 'rs') } as any);
  ({ a: o.entries } = { a: ((..._a: any[]) => 'tu') } as any);
  ({ a: o.delete } = { a: ((..._a: any[]) => 'no') } as any);
  return o;
}
export function objects(): any[] {
  return [make0(), make1(), make2(), make3(), make4(), make5(), make6(), make7(), make8(), make9(), make10(), make11(), make12(), make13(), make14()];
}
const Big = BigInt;
export function bigints(): any[] {
  return [7n, BigInt('7'), BigInt.asIntN(8, 7n), Big(7), { valueOf: () => 7n }];
}
