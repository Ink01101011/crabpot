import pm from './lib.cjs';
export function probe() {
  return pm.test.call(pm, 'a', 'b') + ' / ' + pm.test('c', 'd');
}
