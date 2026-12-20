import { canRun } from '../core/guards.js';
export { canRun };

export function step(role) {
  return canRun(role) ? 'run' : 'skip';
}
