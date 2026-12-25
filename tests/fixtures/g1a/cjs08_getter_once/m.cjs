'use strict';
const state = { n: 10, get next() { return this.n++; } };
Object.defineProperty(exports, 'g', { enumerable: true, get: function () { return state.next; } });
