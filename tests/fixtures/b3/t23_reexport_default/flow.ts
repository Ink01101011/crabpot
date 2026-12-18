import FlowError from "./err";

class Flow {
  n: number;
  constructor(n: number) {
    this.n = n;
  }
  run(): number {
    if (this.n < 0) throw new FlowError("NEG", "negative");
    return this.n * 2;
  }
}

export const VERSION = "1";
export default Flow;
