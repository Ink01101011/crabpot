function Base() { this.n = 'b'; }
Base.prototype.who = function () { return 'I am ' + this.n; };
function Child() { Base.call(this); this.n = 'c'; }
Child.prototype = Object.create(Base.prototype);
Child.prototype.constructor = Child;
export function probe() { const c = new Child(); return [c.who(), c instanceof Child, c instanceof Base, c.constructor === Child, JSON.stringify(c)].join('|'); }
