// J105-MA1 (C02): `export { x }` of an imported binding (an indirect export), re-exported again
// and imported from both modules.
import { canRun } from './flow/steps.js';
import { canRun as allowed, step } from './flow/index.js';

export function probe() {
  return JSON.stringify([canRun('admin'), allowed('guest'), step('owner'), canRun === allowed]);
}
