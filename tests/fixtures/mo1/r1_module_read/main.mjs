export function probe() {
  try { module; return "no"; } catch (e) { return e.name + ": " + e.message + " " + String(e); }
}
