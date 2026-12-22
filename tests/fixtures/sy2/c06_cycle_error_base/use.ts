import { AppError } from './errs.ts';
export class UseError extends AppError { constructor(m: string) { super(m); this.name = 'UseError'; } }
export function fail() { return new UseError('bad'); }
