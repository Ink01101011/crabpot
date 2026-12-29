export class Usage {
  readonly input: number;
  readonly output: number;
  _amount = 0;
  #secret = 7;
  static _factor = 2;
  constructor(input: number, output: number) {
    this.input = input;
    this.output = output;
  }
  get total(): number { return this.input + this.output; }
  sum(): number { return this.input + this.output; }
  get amount(): number { return this._amount; }
  set amount(value: number) { this._amount = value; }
  setAmount(value: number) { this.amount = value; }
  set only(value: number) { this._amount = value * 2; }
  get ['computed'](): number { return this.total + 1; }
  get #privateTotal(): number { return this.#secret + this.total; }
  reveal(): number { return this.#privateTotal; }
  static get factor(): number { return Usage._factor; }
  static set factor(value: number) { Usage._factor = value; }
  static scale(value: number): number { return Usage.factor * value; }
}

export class Derived extends Usage {
  get total(): number { return super.total + 10; }
  get amount(): number { return super.amount; }
  set amount(value: number) { this._amount = value + 1; }
}

export class ErrorUsage extends Error {
  get message(): string { return 'getter'; }
  set message(value: string) {}
  read(): string { return this.message; }
}
