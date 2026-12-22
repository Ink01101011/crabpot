import { fail } from './use.ts';
export class AppError extends Error { code = 'APP'; static boom() { return fail(); } }
