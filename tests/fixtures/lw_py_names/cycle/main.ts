import { other } from './b.ts';
export class $N { v = 3; me() { return [$N.name, this.v]; } }
export class len extends $N { w = 4; }
console.log(other());
