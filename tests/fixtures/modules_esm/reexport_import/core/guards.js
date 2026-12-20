export function canRun(role) {
  return role === 'admin' || role === 'owner';
}
