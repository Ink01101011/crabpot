export class K { static who() { return this.name; } static me() { return this; } }
export function probe() { const f = K.who; let r; try { r = f(); } catch (e) { r = e.constructor.name + ': ' + e.message; } const o = { w: K.who }; return [K.who(), K.me() === K, r, o.w(), K.who.call({ name: 'other' })].join('|'); }
