export class Widget {
  kind(): string { return "public"; }
}
class Ｗidget {
  kind(): string { return "private"; }
}
class Ｇadget {
  kind(): string { return "private-g"; }
}
class Gadget {
  kind(): string { return "private-G"; }
}
export function both(): string {
  return [new Widget().kind(), new Ｗidget().kind(), new Ｇadget().kind(), new Gadget().kind(), new Ｗidget() instanceof Widget].join(",");
}
