function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }

export function probe() {
  const orig = console.warn;
  let n = 0;
  console.warn = function () { n++; };
  const wrapped = console.warn;
  console.warn = orig;
  console.warn = wrapped;
  console.warn('a');
  console.warn = orig;
  return [n, console.warn === orig, typeof wrapped].join();
}
