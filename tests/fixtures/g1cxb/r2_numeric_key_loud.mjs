export function probe() { const a = [1]; a["1.5"] = 3; a[-1] = 2; return JSON.stringify([Object.keys(a), a[-1]]); }
