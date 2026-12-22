import { isSeq } from './ident.ts';
export class Node { kind() { return 'node'; } seq() { return isSeq(this); } }
