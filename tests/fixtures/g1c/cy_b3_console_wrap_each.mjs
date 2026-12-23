function T(f) { try { return JSON.stringify(f()); } catch (e) { return e.name + ': ' + e.message; } }
export function probe() {
  const seen = [];
  for (const m of ["log", "info", "debug", "error", "warn"]) {
    const orig = console[m];
    console[m] = function (x) { seen.push(m + ":" + x); return orig.apply(console, ["inner-" + m]); };
  }
  console.log("a"); console.info("b"); console.debug("c"); console.error("d"); console.warn("e");
  return JSON.stringify(seen);
}
