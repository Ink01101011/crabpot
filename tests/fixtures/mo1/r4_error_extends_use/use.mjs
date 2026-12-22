import { AppError } from './errs.mjs';
import { log, attempt } from './log.mjs';
log.push(attempt(() => typeof AppError));
export class SubError extends AppError {}
export function describe(e) { return (e instanceof AppError) + "," + (new SubError("y") instanceof AppError); }
