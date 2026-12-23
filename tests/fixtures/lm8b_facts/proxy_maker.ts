// J105-LM8b (J105-LMR5 M1): the file that makes the Proxies; `proxies.ts` never names one.
export function proxies(): any[] {
  const plain = new Proxy([1, 2], {});
  const trapped = new Proxy([3, 4] as any[], { get: (t: any, k: any, r: any) => (k === 'length' ? 1 : Reflect.get(t, k, r)) });
  const nested = new Proxy(new Proxy(['a'], {}), {});
  const object = new Proxy({ length: 5 }, {});
  return [plain, trapped, nested, object, [7, 8], 'text', null];
}
