export function probe() {
  const r = /a/;
  r.state = 1;
  return Object.keys(r).join(",");
}
