export class sum {
  v: number;
  constructor() { this.v = 3; }
}
export function total(): number { return new sum().v; }
