const log = [];
function rhs() { log.push("rhs"); return 1; }
export function probe() {
  try { exports.x = rhs(); return "no"; } catch (e) { return e.message + " [" + log.join(",") + "]"; }
}
