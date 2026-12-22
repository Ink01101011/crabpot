class K { m() {} }
function d() {}
export function probe() {
  const k = new K();
  return [typeof function () {}, typeof (() => 0), typeof K, typeof parseInt, typeof d,
    typeof k.m, typeof d.bind(null), typeof Math.max, typeof [].map].join(',');
}
