import { probe as s2_async } from './s2_async.mjs';
import { probe as t2_async } from './t2_async.mjs';
import { probe as t2_async_dropped } from './t2_async_dropped.mjs';
import { probe as t5_loop_async_await } from './t5_loop_async_await.mjs';
export async function probe() {
  const out = [];
  out.push('s2_async ' + (await s2_async()));
  out.push('t2_async ' + (await t2_async()));
  out.push('t2_async_dropped ' + (await t2_async_dropped()));
  out.push('t5_loop_async_await ' + (await t5_loop_async_await()));
  return out.join('\n');
}
