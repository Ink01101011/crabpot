class E extends Error { get message() { return 'own:' + this._m } set message(v) { this._m = v } }
class F extends E {}
class H extends F { constructor(x) { super(x); this.x = x } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new F('m').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new F().message); } catch (e) { out.push(bad(e)); }
  try { out.push(new H('q').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new H('q').x); } catch (e) { out.push(bad(e)); }
  try { out.push(String(new H('z'))); } catch (e) { out.push(bad(e)); }
  try { out.push(new H('q') instanceof E); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new F('m').message]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [new F().message]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [new H('q').message]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [new H('q').x]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [String(new H('z'))]; } catch (e) { return [bad(e)]; } }
export function e5() { try { return [new H('q') instanceof E]; } catch (e) { return [bad(e)]; } }
