function f(a, b) { return [this.n, a, b].join('-'); }
export function probe() { const args = [{ n: 'N' }, 1, 2]; return [f.call(...args), f.apply(...[{ n: 'M' }, [3, 4]])].join(','); }
