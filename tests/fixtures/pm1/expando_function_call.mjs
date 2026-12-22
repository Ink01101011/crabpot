function main(x) { return main.helper(x) + 1; }
main.helper = function (x) { return x * 10; };
main.VERSION = '1.0';
export function probe() { return [main(2), main.VERSION, main.helper(3)].join('|'); }
