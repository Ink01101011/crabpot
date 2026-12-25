const ALL = ["length","constructor","__proto__","at","concat","copyWithin","fill","find","findIndex","findLast","findLastIndex","lastIndexOf","pop","push","reverse","shift","unshift","slice","sort","splice","includes","indexOf","join","keys","entries","values","forEach","filter","flat","flatMap","map","every","some","reduce","reduceRight","toLocaleString","toString","toReversed","toSorted","toSpliced","with","hasOwnProperty","isPrototypeOf","propertyIsEnumerable","valueOf","__defineGetter__","__lookupSetter__",
 "[1]","1.5","-1","01","1 "," 1","","x","index","input","groups","raw","size","get","toJSON","then","group","NaN","Infinity","4294967295","4294967296","1e3","item","name","undefined","null"];
export function probe() {
  const xs = [7, , 9], ys = [1, 2], zs = new Array(3), f = Object.freeze([1]);
  const nums = [0, 1, 2, 3, -1, 1.5, NaN, true, null, undefined];
  return JSON.stringify([ALL.map((k) => [k in xs, k in ys, k in zs, k in f].map(Number).join("")), nums.map((k) => [k in xs, k in ys].map(Number).join(""))]);
}
