import { a } from './a.mjs';
export default class Dee {}
export function f() { return "f:" + typeof a; }
export let k = 3;
export function useA() { return a + k; }
