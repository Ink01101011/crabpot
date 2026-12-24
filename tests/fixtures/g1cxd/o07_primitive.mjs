const show = (...a) => a.map((v) => (v === undefined ? 'U' : typeof v === 'string' ? v : JSON.stringify(v))).join('|');
const create = Object.create;
function put(o, k, v) { o[k] = v }
export function probe() { const out = []; for (const p of [undefined, 1, 'x']) { try { put(create(p), Symbol(), 1); out.push('no') } catch (e) { out.push(e.name + ': ' + e.message) } } try { put(Object.create(true), Symbol(), 1) } catch (e) { out.push(e.message) } return show(...out) }
