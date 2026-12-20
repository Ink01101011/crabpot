// J105-MA1 (C02): `export * as ns`, imported by name from the module that exports it.
import { util, VERSION } from './index.js';

export function probe() {
  return JSON.stringify([Object.keys(util), util.alpha + util.zeta, VERSION, JSON.stringify(util)]);
}
