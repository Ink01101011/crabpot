var objectCreate = Object.create;
function baseCreate(proto) { if (objectCreate) { return objectCreate(proto); } return {}; }
export function probe() { var p = { greet: 'hi' }; var o = baseCreate(p); var n = baseCreate(null); return [o.greet, Object.keys(o).length, Object.getPrototypeOf(o) === p, Object.getPrototypeOf(n) === null, typeof objectCreate, objectCreate === Object.create, objectCreate.name, objectCreate.length].join(' | '); }
