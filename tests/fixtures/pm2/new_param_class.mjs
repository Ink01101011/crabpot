class Box { constructor(v) { this.v = v; } get() { return this.v; } }
function make(Class, v) { return new Class(v); }
export function probe() { const b = make(Box, 3); return [b.get(), b instanceof Box, b.constructor === Box].join('|'); }
