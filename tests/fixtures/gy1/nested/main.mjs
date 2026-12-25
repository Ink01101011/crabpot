import { probe as s2_reenter } from './s2_reenter.mjs';
import { probe as s3_expr } from './s3_expr.mjs';
import { probe as s3_hoisted } from './s3_hoisted.mjs';
import { probe as t2_ts_like } from './t2_ts_like.mjs';
import { probe as t3_decl } from './t3_decl.mjs';
import { probe as t3_finally } from './t3_finally.mjs';
import { probe as t3_new } from './t3_new.mjs';
import { probe as t3_this } from './t3_this.mjs';
export function probe() {
  const out = [];
  out.push('s2_reenter ' + (s2_reenter()));
  out.push('s3_expr ' + (s3_expr()));
  out.push('s3_hoisted ' + (s3_hoisted()));
  out.push('t2_ts_like ' + (t2_ts_like()));
  out.push('t3_decl ' + (t3_decl()));
  out.push('t3_finally ' + (t3_finally()));
  out.push('t3_new ' + (t3_new()));
  out.push('t3_this ' + (t3_this()));
  return out.join('\n');
}
