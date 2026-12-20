// J105-MA3: class members whose names start with `_` are ordinary own members: read through
// `this` and from outside, written, listed by Object.keys and spread, and `in`.
class Registry {
  _meta: Record<string, string> = {};
  _map: Map<string, number> = new Map();
  _count = 0;
  label = "reg";

  add(key: string, value: number): void {
    this._map.set(key, value);
    this._meta[key] = String(value);
    this._count += 1;
  }

  _size(): number {
    return this._map.size;
  }
}

class Cached<T> {
  _getter: (() => T) | undefined;
  _value: T | undefined;

  constructor(getter: () => T) {
    this._getter = getter;
    this._value = undefined;
  }

  get value(): T {
    const getter = this._getter;
    if (getter !== undefined) {
      this._value = getter();
      this._getter = undefined;
    }
    return this._value as T;
  }
}

function readAny(o: any, key: string): unknown {
  return o[key];
}

export function probe(): string {
  const r = new Registry();
  r.add("a", 1);
  r.add("b", 2);
  let calls = 0;
  const c = new Cached(() => {
    calls += 1;
    return calls * 10;
  });
  const first = c.value;
  const second = c.value;
  const any: any = r;
  any._count = 7;
  return JSON.stringify([
    r._size(),
    r._count,
    r._meta,
    Object.keys(r),
    readAny(r, "_count"),
    "_meta" in r,
    "_size" in r,
    Object.keys({ ...r }),
    first,
    second,
    calls,
    c._getter === undefined,
    Object.keys(c),
  ]);
}
