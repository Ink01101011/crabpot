let m = '';
try { exports.x = 1; } catch (e) { m = e.message; }
export const caught = m;
