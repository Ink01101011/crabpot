function mergeDefs(...defs: any[]): any {
  const out: any = {};
  for (const d of defs) Object.defineProperties(out, Object.getOwnPropertyDescriptors(d));
  return out;
}
export function probe(): string {
  const b = { _zod: { def: { catchall: 'never', checks: undefined as any } } };
  const a = { _zod: { def: { type: 'object', checks: [1] } } };
  const def = mergeDefs(a._zod.def, {
    shape: { k: 1 },
    get catchall() { return b._zod.def.catchall; },
    checks: b._zod.def.checks ?? [],
  });
  const first = def.catchall;
  b._zod.def.catchall = 'unknown';
  const d = Object.getOwnPropertyDescriptor(def, 'catchall')!;
  const std: any = {
    _cache: null as any,
    get '~standard'() { return this._cache ?? (this._cache = { vendor: 'z', version: 1 }); },
    set '~standard'(v: any) { Object.defineProperty(this, '~standard', { value: v }); },
  };
  const s1 = std['~standard'];
  std['~standard'] = { vendor: 'other' };
  return JSON.stringify([first, def.catchall, typeof d.get, Object.keys(def), def.checks, s1, std['~standard'], s1 === std._cache]);
}
