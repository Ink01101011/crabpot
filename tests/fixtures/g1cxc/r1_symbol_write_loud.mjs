export function probe() { const k = Symbol('k'), v = new DataView(new ArrayBuffer(1)); try { v[k] = 1; } catch (e) { return 'caught ' + e.message; } return v[k]; }
