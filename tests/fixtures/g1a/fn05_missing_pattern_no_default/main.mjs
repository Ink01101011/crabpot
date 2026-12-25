import pm from './lib.cjs';
export function probe() {
  try {
    return pm.test('a', 'b');
  } catch (e) {
    return `${e.name}: ${e.message}`;
  }
}
