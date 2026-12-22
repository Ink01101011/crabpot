const t = (f) => { try { return String(f()); } catch (e) { return e.constructor.name + ': ' + e.message; } };
function make(Class) { return new Class(); }
export function probe() { return [t(() => make(5)), t(() => make('s')), t(() => make(undefined))].join('|'); }
