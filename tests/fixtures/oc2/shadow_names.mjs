const asParameter = (Math, Number) => [Math.PI, Number.parseFloat('1.5')];
function asLocal() {
  const Math = { PI: 'local pi' };
  const Number = { parseFloat: (s) => s + '?' };
  return [Math.PI, Number.parseFloat('1.5')];
}
export function probe() {
  return [...asParameter({ PI: 'argument' }, { parseFloat: () => 0 }), ...asLocal(), Math.PI, Number.parseFloat('1.5')].join('|');
}
