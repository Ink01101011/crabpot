function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const orig = console.warn;
  const seen = [];
  console.warn = function (m) { seen.push(m); if (seen.length < 4) orig.call(console, 'inner'); };
  console.warn('x');
  console.warn = orig;
  return JSON.stringify(seen);
}
