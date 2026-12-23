function make() {
  return 'a,b,c';
}
export function probe() {
  const s = make();
  return String(s.split(',', 2, 'extra'));
}
