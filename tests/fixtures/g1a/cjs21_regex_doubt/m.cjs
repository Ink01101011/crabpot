'use strict';
const s = 'abc';
let hit = false;
if (s) /b/.test(s) && (hit = true);
exports.a = hit;
