// J105-MA3: an abstract class is an ordinary class at run time; its abstract members are
// type-only. A concrete subclass (here of an abstract Error class) implements them.
export abstract class Base {
  constructor(..._args: unknown[]) {}
}

abstract class Shape {
  abstract area(): number;
  abstract readonly kind: string;
  static unit(): string {
    return "cm";
  }
}

abstract class AppError extends Error {
  abstract code(): string;
}

class NotFound extends AppError {
  code(): string {
    return "E404";
  }
}

function measure(s: Shape): number {
  return s.area();
}

export function probe(): string {
  const e = new NotFound("missing");
  return JSON.stringify([Shape.unit(), e.message, e.code(), e instanceof Error, typeof measure]);
}
