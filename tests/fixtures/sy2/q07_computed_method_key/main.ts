const k = 'dyn';
const o = { ['lit'](a: number) { return a + 1; }, [k + '2'](x: string) { return x + '!'; }, [1 + 1]() { return 'two'; } };
export function probe() { return [o.lit(1), (o as any).dyn2('a'), Object.keys(o).join()].join('|'); }
