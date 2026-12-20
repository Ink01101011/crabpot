import load from './a.js'
export function probe() {
  return JSON.stringify(load())
}
