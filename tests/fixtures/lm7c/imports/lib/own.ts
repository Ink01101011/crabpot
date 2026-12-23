export const Object: any = { keys: () => 'imported', is: () => 'imp-is' };
export const O: any = { keys: () => 'O-imported' };
export const s: any = 'imp😀';
export const n: any = { length: 'nlen', 1: 'n1' };
export const Array: any = { isArray: () => 'imp-arr' };
export const String: any = (x: any) => 'imp-str' + x;
export function toString(x: any): any { return 'fn' + x; }
export class K { toString(x: any): any { return 'cls' + x; } hit(x: any): any { return 'hit' + x; } }
