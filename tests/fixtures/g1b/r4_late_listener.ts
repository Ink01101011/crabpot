export function probe(): string {
  const s = AbortSignal.abort();
  let n = 0;
  const f = () => { n++; };
  s.addEventListener('abort', f);
  s.removeEventListener('abort', f);
  s.addEventListener('abort', () => { n += 10; }, { once: true });
  return String(n);
}
