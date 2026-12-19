const U = /'[^'\n]{2,}'/u;
const PLAIN = /'[^'\n]{2,}'/;

export function probe(): string {
  const subjects = ["'😀'", "'ab'", "'a😀'", "x"];
  return JSON.stringify(subjects.map((s) => [U.test(s), PLAIN.test(s)]));
}
