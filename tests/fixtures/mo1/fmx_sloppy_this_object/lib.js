function g() { return this.v; }
exports.probe = function () {
  const o = { v: 3, g: g };
  return String(o.g()) + "," + String(g.call({ v: 4 }));
};
