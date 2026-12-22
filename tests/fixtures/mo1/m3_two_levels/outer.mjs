import { inner } from './inner.mjs';
export const outer = typeof module === 'undefined' ? inner : module.y;
