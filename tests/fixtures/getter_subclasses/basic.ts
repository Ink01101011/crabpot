export class Usage {
  readonly input: number;
  readonly output: number;
  constructor(input: number, output: number) {
    this.input = input;
    this.output = output;
  }
  get total(): number { return this.input + this.output; }
  sum(): number { return this.input + this.output; }
  get mapped(): number[] { return [1, 2].map(value => value + this.input); }
}
