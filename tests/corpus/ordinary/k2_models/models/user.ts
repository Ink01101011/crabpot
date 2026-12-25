import { Model } from './base.ts';
export class User extends Model {
  static table = 'users';
  name: string; roles: Set<string>;
  constructor(id: number, name: string, ...roles: string[]) { super(id); this.name = name; this.roles = new Set(roles); }
  describe() { return `${super.describe()} ${this.name} [${[...this.roles]}]`; }
}
export class Admin extends User {
  constructor(id: number, name: string) { super(id, name, 'admin', 'user'); }
}
