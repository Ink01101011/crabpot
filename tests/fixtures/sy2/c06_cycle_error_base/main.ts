import { UseError } from './use.ts';
import { AppError } from './errs.ts';
export function probe() { const e = AppError.boom(); return [e instanceof AppError, e instanceof UseError, e.code, String(e)].join('|'); }
