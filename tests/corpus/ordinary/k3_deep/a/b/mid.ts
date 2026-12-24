import { Deep, recurse } from './c/deep.ts';
import { registry } from '../registry.ts';
registry.push('mid-load');
export function make(tags: string[]) { return tags.map((t) => new Deep(t)).length + recurse(tags.length); }
