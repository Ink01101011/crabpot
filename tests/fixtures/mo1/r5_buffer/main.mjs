import { btoa, atob } from 'node:buffer';
export function probe() {
  let bad;
  try { btoa("\u0100"); bad = "no"; } catch (e) { bad = e.name; }
  return [btoa("hi"), atob("aGk="), atob(" YQ "), bad].join("|");
}
