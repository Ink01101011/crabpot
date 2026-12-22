export function probe() {
  return ['s' instanceof String, 1 instanceof Number, true instanceof Boolean, 's' instanceof Object,
    ({}) instanceof Object, [] instanceof Object, null instanceof Object, (() => 0) instanceof Object,
    (() => 0) instanceof Function].join(',');
}
