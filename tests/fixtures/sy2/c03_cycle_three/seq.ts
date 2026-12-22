import { Node } from './node.ts';
export class Seq extends Node { kind() { return 'seq:' + super.kind(); } }
