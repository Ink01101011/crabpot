class E1 extends Error { }
function sub(params) { let D; if (params.Parent) { D = class extends params.Parent { }; Object.defineProperty(D, 'name', { value: 'Named' }); } return D; }
export function probe() { const D = sub({ Parent: E1 }); const e = new D('m'); return [D.name, e instanceof E1, e instanceof Error, e.message].join('|'); }
