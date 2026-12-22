export function probe() {
  const n = Object(1), s = Object("ab"), b = Object(true);
  return [n instanceof Number, s instanceof String, b instanceof Boolean, n instanceof Object, n instanceof String,
    n.constructor === Number, s.constructor.name, b.constructor === Boolean, Object.prototype.constructor.name].join("|");
}
