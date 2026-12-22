import { A } from './a.ts';
export class B extends A { who() { return 'B>' + super.who(); } }
