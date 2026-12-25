import pm from './lib.cjs';
export function probe() {
  const t = pm.test;
  return t('only');
}
