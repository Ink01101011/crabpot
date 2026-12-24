const er = (f) => { try { return f(); } catch (e) { return e.name + ': ' + e.message; } };
const log = [];
const h = { get(o, k, r) { log.push(String(k)); return Reflect.get(o, k, r); }, has(o, k) { log.push('has ' + String(k)); return k in o; } };
const px = (v, g = {}) => new Proxy(v, g);
export function probe() {
  return (() => { try { return JSON.stringify((() => { const { proxy, revoke } = Proxy.revocable([1], {}); revoke(); return [er(() => [proxy].flat()), er(() => [1].flatMap(() => proxy)), [proxy].flat(0).length, er(() => [px([1], { get() { throw new RangeError('g'); } })].flat())]; })()); } catch (e) { return e.name + ': ' + e.message; } })();
}
