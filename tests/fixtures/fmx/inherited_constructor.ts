function attempt(f: () => unknown): unknown { try { return f(); } catch (e) { const x = e as Error; return x.name + ':' + x.message; } }
class K { v = 1; }
export function probe(): string {
  const o: any = {};
  const key = 'constructor';
  const arrow = () => 1;
  function decl(a: number): number { return a; }
  const u = new Uint8Array(2);
  const b = Buffer.from('ab');
  const out: unknown[] = [
    o[key] === Object, typeof o[key], o.constructor === Object, ({ constructor: 5 } as any)[key],
    arrow.constructor === decl.constructor, (arrow as any).constructor.name, typeof arrow.constructor, (K as any).constructor === arrow.constructor,
    u.constructor === Uint8Array, b.constructor === Buffer, b.constructor.name, u.constructor.name,
    [1].constructor === Array, new Date(0).constructor === Date, /x/.constructor === RegExp,
  ];
  return JSON.stringify(out);
}
