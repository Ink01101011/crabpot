import { CacheError, bump } from './types.ts';
import { keyOf } from '../util/key.ts';
export class Cache {
  store = new Map<string, unknown>();
  static instances: Cache[] = [];
  constructor() { Cache.instances.push(this); }
  put(parts: unknown[], value: unknown) { const k = keyOf(...parts); if (this.store.has(k)) throw new CacheError('dup ' + k); this.store.set(k, value); return bump(); }
  get(...parts: unknown[]) { return this.store.get(keyOf(...parts)); }
}
