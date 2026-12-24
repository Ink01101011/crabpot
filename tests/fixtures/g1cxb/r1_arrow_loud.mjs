const id = (x) => x; const arrow = () => 1;
export function probe() { try { class C extends id(arrow) {} return "ok"; } catch (e) { return e.name + ": " + e.message; } }
