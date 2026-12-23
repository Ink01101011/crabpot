import pm from './lib.cjs';
export function probe() {
  return pm.test('foo/bar', /^b$/) + ' ' + pm('x');
}
