class E extends Error { constructor(a) { super(a); this.copy = this.message; } get message() { return 'own' } up() { return super.message } own() { return this.message } }
function bad(e) { return (String(e.message).startsWith('crabpot') ? 'crabpot: ' : '') + 'T:' + e.name }
export function probe() {
  const out = [];
  try { out.push(new E('m').copy); } catch (e) { out.push(bad(e)); }
  try { out.push(new E('m').up()); } catch (e) { out.push(bad(e)); }
  try { out.push(new E('m').own()); } catch (e) { out.push(bad(e)); }
  try { out.push(new E().copy); } catch (e) { out.push(bad(e)); }
  return JSON.stringify(out);
}
export function js(x) { return JSON.stringify(x); }
export function e0() { try { return [new E('m').copy]; } catch (e) { return [bad(e)]; } }
export function e1() { try { return [new E('m').up()]; } catch (e) { return [bad(e)]; } }
export function e2() { try { return [new E('m').own()]; } catch (e) { return [bad(e)]; } }
export function e3() { try { return [new E().copy]; } catch (e) { return [bad(e)]; } }
