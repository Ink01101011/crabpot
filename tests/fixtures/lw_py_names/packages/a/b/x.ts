import { m, bump } from '../../index.ts';
import { m as n, bump as b2, $Q } from '../index.ts';
export const up = () => [m, bump(), m, n, b2(), b2(), n, new $Q().v];
