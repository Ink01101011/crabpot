export function probe() { const a = {}; const b = Object.create(a); try { Object.setPrototypeOf(a, b); return 'no'; } catch (e) { return e.constructor.name + ': ' + e.message; } }
