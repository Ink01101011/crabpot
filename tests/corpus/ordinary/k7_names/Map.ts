export class Map { kind = 'user map'; set(a: number) { return 'set ' + a; } }
export class Error { constructor(public_: string) { this.message = public_; } message: string; }
