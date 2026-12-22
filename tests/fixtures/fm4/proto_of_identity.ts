export function probe(): string {
  const o: unknown = [];
  return [Object.getPrototypeOf([]) === Array.prototype, Object.getPrototypeOf('s') === String.prototype,
    Object.getPrototypeOf(1) === Number.prototype, Object.getPrototypeOf({}) === Object.prototype,
    Object.getPrototypeOf(new Map()) === Map.prototype, o === Array.prototype, Array.prototype === Array.prototype,
    Object.getPrototypeOf([]) === Object.prototype].join(',');
}
