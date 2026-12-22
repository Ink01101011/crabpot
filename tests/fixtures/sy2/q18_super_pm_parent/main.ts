function Animal(name) { this.name = name; }
Animal.prototype.speak = function () { return this.name + ' speaks'; };
class Dog extends Animal { constructor(n) { super(n); this.kind = 'dog'; } bark() { return this.speak() + '!'; } }
export function probe() { const d = new Dog('rex'); return [d.bark(), d instanceof Dog, d instanceof Animal, JSON.stringify(d)].join('|'); }
