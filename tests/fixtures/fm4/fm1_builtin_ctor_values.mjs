const S = String, N = Number, B = Boolean, A = Array, O = Object, M = Map;
export function probe() {
  return [S(5), N('7') + 1, B(''), A.isArray(new A(2)), O.keys({ q: 1 }).length, new M([[1, 2]]).get(1),
    S.name, N.length, M.name, S === String].join(',');
}
