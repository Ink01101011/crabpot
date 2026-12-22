// J105-TF2X (TF2R M2): an integer literal that rounds to exactly +-2^53 is the number model's int, as Node's
// Number.isInteger answer within 2^53 is; 2^53 + 2 stays a float.
export function litsArr(): number[] { return [9007199254740993, 9007199254740992, -9007199254740993, -9007199254740992, 9007199254740994, 9007199254740991]; }
export function litOne(): number { return 9007199254740993; }
export function litNeg(): number { return -9007199254740992; }
export function litAdd(): number { const a = 9007199254740992; return a + 1; }
export function litSub(): number { const a = 9007199254740992; return a - 1; }
export function litObj(): any { return { a: 9007199254740992, b: 2 ** 53 }; }
export function litKey(): string[] { const o: any = {}; o[9007199254740992] = 1; return Object.keys(o); }
export function litEq(x: number): boolean { return x === 9007199254740992; }
