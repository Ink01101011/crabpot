export function probe() {
  const out = [];
  try { out.push(typeof module.exports); } catch (e) { out.push(e.name, e.message); }
  try { out.push(String(exports)); } catch (e) { out.push(e.message); }
  out.push(typeof module == "undefined", typeof exports != "object", "undefined" === typeof require);
  return out.join("|");
}
