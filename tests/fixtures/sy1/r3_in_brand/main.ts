// `#x in o`: a plain object, the class's instance, a subclass's, another class with its own #x.
class Base extends Error {
  #x = 1
  static has(o: object): boolean { return #x in o }
}
class Sub extends Base {}
class Other extends Error {
  #x = 2
  static has(o: object): boolean { return #x in o }
}
export function probe(): string {
  return JSON.stringify([Base.has({}), Base.has(new Base('a')), Base.has(new Sub('b')), Base.has(new Other('c')),
    Other.has(new Other('d')), Other.has(new Base('e'))])
}
