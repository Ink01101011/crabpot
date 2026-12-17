// Test driver only: the dependency functions are read unchanged from the pinned Git revision.
import { independenceConflicts } from './independence.ts';
import { frozenChanges } from './frozen.ts';

export function probe(): string {
  return JSON.stringify([
    independenceConflicts(['A', 'B', 'A', 'a'], ['A', 'a']),
    independenceConflicts('B', ['A']),
    frozenChanges({a: '1', b: 2}, {a: '1', b: 3}),
    frozenChanges({a: '1', b: 2}, undefined),
    frozenChanges({a: '1', b: 2}, {a: '2', b: 2}, ['b', 'a']),
    frozenChanges({a: undefined, b: null}, {b: undefined}),
    independenceConflicts(['é', 'é', '🐓'], ['é', '🐓']),
  ]);
}
