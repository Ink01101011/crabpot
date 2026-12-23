const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
const arrow = () => 1;
export function probe() { return [t(() => ({}) instanceof arrow)].join('|'); }
