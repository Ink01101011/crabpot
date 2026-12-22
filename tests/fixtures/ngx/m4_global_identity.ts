// J105-NGX (NGR m4, probe r41): the global object's process, console, navigator, global and globalThis are the
// objects the globals name; self is not a property in Node.
export function probe(): void {
  console.log(
    global.process === process,
    global.console === console,
    globalThis.global === global,
    typeof globalThis.self,
    global === globalThis,
  );
  console.log(
    globalThis.process === process,
    globalThis.navigator === navigator,
    global.globalThis === globalThis,
    globalThis.process.platform === process.platform,
  );
}
