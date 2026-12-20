let level = 1;
export function raise(): void {
  level = level * 2;
}
export { level as current };
