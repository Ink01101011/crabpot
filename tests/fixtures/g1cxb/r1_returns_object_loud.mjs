function R() { return { other: 1 }; } R.prototype.z = 1;
export function probe() { class C extends R { q = 1; } return JSON.stringify(new C()); }
