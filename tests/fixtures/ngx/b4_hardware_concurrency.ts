// J105-NGX (B4): navigator.hardwareConcurrency is the processors online as libuv counts them, whatever Python's
// own CPU override says (the test runs Python with `-X cpu_count=2` and PYTHON_CPU_COUNT=3).
// env: PYTHON_CPU_COUNT=3
// python: -X cpu_count=2
export function probe(): void {
  console.log(navigator.hardwareConcurrency);
}
