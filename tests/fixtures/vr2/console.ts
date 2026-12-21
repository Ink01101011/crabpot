// J105-VR2: console.log / info / error / warn of primitive arguments. `probe` prints; Node's stdout and stderr
// for it are console.node.stdout.txt and console.node.stderr.txt (Node v26.13.0).
export function probe(): void {
  const zero: number = 0;
  const big: bigint = 123n;
  console.log("hello");
  console.log("a", "b", "c");
  console.log();
  console.log("a", 1, true, null, undefined);
  console.log(-zero, zero, NaN, Infinity, -Infinity);
  console.log(1e21, 1e-7, 0.1 + 0.2, 123456789012345680000, 5e-324);
  console.log(big, -5n);
  console.log(42);
  console.log(true);
  console.log(null);
  console.log(undefined);
  console.log("100%");
  console.log("a", "%s", "%d");
  console.log(1, "%s");
  console.log("😄 and \u00e9 and \ud800 and \udc00 end");
  console.log("tab\there", "newline\nnext");
  console.log("");
  console.log("", "");
  console.info("info", 1);
  console.error("error", -zero);
  console.warn("warn", 2n, false);
  console.error();
  console.warn("");
}
