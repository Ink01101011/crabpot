const log = [];
function arg() { log.push("arg"); return "fs"; }
export function probe() {
  try { require(arg()); return "no"; } catch (e) { return e.name + ": " + e.message + " [" + log.join(",") + "]"; }
}
