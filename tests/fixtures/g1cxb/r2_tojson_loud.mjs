export function probe() { const a = [1]; a.toJSON = () => "j"; return JSON.stringify(a); }
