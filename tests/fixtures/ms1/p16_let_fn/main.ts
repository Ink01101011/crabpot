// A module `let` bound to a function: called, then reassigned by a module function.
let greet = (name: string): string => "hello " + name;
export let shout = (s: string, times = 2): string => s.toUpperCase().repeat(times);

function swap(): void {
  greet = (name: string): string => "bye " + name;
}

export function probe(): string {
  const first = greet("a");
  swap();
  return JSON.stringify([first, greet("b"), shout("x"), shout("y", 3)]);
}
