function make() {
  const f = function () {
    return 1;
  };
  f.split = function (a) {
    return 'split ' + a;
  };
  return f;
}
export function probe() {
  let g = make();
  return g.split('x', 'y', 'z');
}
