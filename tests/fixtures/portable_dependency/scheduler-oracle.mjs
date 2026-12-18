// Node-only oracle for the actual installed, pinned consumer dependencies.
// No scheduling/sorting implementation lives here; these cases call public APIs.
import { ExFlow, ExFlowRuntimeError } from 'ex-flow';
import { mergeSort } from 'exsorted/base';
import { radixSort } from 'exsorted/non-compare';
import { timSort } from 'exsorted';

function plan(nodes) {
  const flow = new ExFlow({log: 'error'});
  for (const [id, dependsOn, priority] of nodes) {
    flow.addEntity({id, dependsOn, priority, data: {id}});
  }
  const result = flow.resolveExecutionPlan();
  return {batches: result.batches.map(batch => batch.map(n => n.id)),
          sequence: result.fullSequence.map(n => n.id)};
}
function rejected(nodes) {
  try {
    plan(nodes);
  } catch (error) {
    return {type: error instanceof ExFlowRuntimeError, code: error.code};
  }
  throw new Error('invalid graph was accepted');
}
const scheduler = {
  diamond: plan([['A', [], 2], ['B', ['A'], 1], ['C', ['A'], 1], ['D', ['B', 'C'], 2]]),
  priority: plan([['low', [], 1], ['high', [], 3], ['middle', [], 2]]),
  cycle: rejected([['X', ['Y'], 1], ['Y', ['X'], 1]]),
  missing: rejected([['X', ['unknown'], 1]]),
};
const rows = [{id:'a',k:2},{id:'b',k:-1},{id:'c',k:2},{id:'d',k:-1}];
const sorting = {};
for (const [name, sort, selector] of [
  ['merge', mergeSort, (a,b) => a.k-b.k],
  ['radix', radixSort, row => row.k],
  ['tim', timSort, (a,b) => a.k-b.k],
]) {
  const input = rows.slice();
  const result = sort(input, selector);
  sorting[name] = {order: result.map(row => row.id), sameArray: result === input,
                   inputAfter: input.map(row => row.id)};
}
console.log(JSON.stringify({scheduler, sorting}));
