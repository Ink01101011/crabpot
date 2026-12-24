class Math { static PI = 'my pi'; static SQRT2 = 7; }
class Number { static parseFloat(s) { return s + '!'; } }
export function probe() { return [Math.PI, Math.SQRT2 + 1, Number.parseFloat('1.5')].join('|'); }
