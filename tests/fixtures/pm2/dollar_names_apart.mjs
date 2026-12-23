const $a = 1; const _Sa = 2; let a$b = 3; const a_Sb = 4; const a$_b = 5;
export function $exp(x) { return x; }
export function probe() { return [$a, _Sa, a$b, a_Sb, a$_b, $exp(6)].join("|"); }
