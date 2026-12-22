import { Leaf } from './leaf.ts';
export class Base { tag() { return 'base'; } static leaf() { return new Leaf(); } }
