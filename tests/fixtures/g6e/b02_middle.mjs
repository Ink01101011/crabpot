class A extends Error {}
class M extends A { get message() { return 'own' } }
class Z extends M { }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new A('a').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new M('m').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new Z('z').message); } catch (e) { out.push(bad(e)); }
  try { out.push(new Z().message); } catch (e) { out.push(bad(e)); }
  try { out.push(new A().message); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new A('a').message]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [new M('m').message]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [new Z('z').message]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [new Z().message]; } catch (e) { return [bad(e)]; } }
export function e4() { try { return [new A().message]; } catch (e) { return [bad(e)]; } }
