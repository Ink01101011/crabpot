'use strict';
const boom = { get x() { throw new Error('boom'); } };
Object.defineProperty(exports, 't', { enumerable: true, get() { return boom.x; } });
exports.ok = 1;
