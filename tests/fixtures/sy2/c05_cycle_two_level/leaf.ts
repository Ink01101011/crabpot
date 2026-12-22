import { Mid } from './mid.ts';
export class Leaf extends Mid { tag() { return 'leaf>' + super.tag(); } }
