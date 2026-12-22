export const log = [];
export function attempt(f) { try { return String(f()); } catch (e) { return e.name + ": " + e.message; } }
