import { describe } from './use.mjs';
export class AppError extends Error {}
export function check() { return describe(new AppError("x")); }
