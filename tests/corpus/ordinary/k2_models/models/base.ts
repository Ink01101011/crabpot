export abstract class Model {
  static table = 'base';
  static rows = new Map<string, Model[]>();
  id: number;
  constructor(id: number) { this.id = id; }
  save(): this {
    const t = (this.constructor as typeof Model).table;
    if (!Model.rows.has(t)) Model.rows.set(t, []);
    Model.rows.get(t)!.push(this);
    return this;
  }
  describe() { return `${this.constructor.name}(${this.id})`; }
}
