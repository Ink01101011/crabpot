let N = 0;
function hit(x?: any): any { N += 1; return x; }
function boom(): any { throw new RangeError('arg'); }
class Known { zzz(x: any): any { return x; } }
function made(): any { return new Known().zzz(null); }

// at
function p0(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.at(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.at(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.at(hit()) === undefined, N); return out;
}

// charAt
function p1(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.charAt(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.charAt(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.charAt(hit()) === undefined, N); return out;
}

// charCodeAt
function p2(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.charCodeAt(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.charCodeAt(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.charCodeAt(hit()) === undefined, N); return out;
}

// codePointAt
function p3(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.codePointAt(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.codePointAt(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.codePointAt(hit()) === undefined, N); return out;
}

// concat
function p4(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.concat(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.concat(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.concat(hit()) === undefined, N); return out;
}

// endsWith
function p5(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.endsWith(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.endsWith(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.endsWith(hit()) === undefined, N); return out;
}

// includes
function p6(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.includes(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.includes(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.includes(hit()) === undefined, N); return out;
}

// indexOf
function p7(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.indexOf(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.indexOf(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.indexOf(hit()) === undefined, N); return out;
}

// lastIndexOf
function p8(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.lastIndexOf(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.lastIndexOf(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.lastIndexOf(hit()) === undefined, N); return out;
}

// localeCompare
function p9(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.localeCompare(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.localeCompare(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.localeCompare(hit()) === undefined, N); return out;
}

// match
function p10(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.match(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.match(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.match(hit()) === undefined, N); return out;
}

// normalize
function p11(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.normalize(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.normalize(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.normalize(hit()) === undefined, N); return out;
}

// padEnd
function p12(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.padEnd(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.padEnd(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.padEnd(hit()) === undefined, N); return out;
}

// padStart
function p13(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.padStart(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.padStart(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.padStart(hit()) === undefined, N); return out;
}

// repeat
function p14(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.repeat(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.repeat(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.repeat(hit()) === undefined, N); return out;
}

// replace
function p15(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.replace(hit(), 1); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.replace(boom(), 1); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.replace(hit(), 1) === undefined, N); return out;
}

// search
function p16(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.search(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.search(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.search(hit()) === undefined, N); return out;
}

// slice
function p17(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.slice(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.slice(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.slice(hit()) === undefined, N); return out;
}

// split
function p18(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.split(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.split(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.split(hit()) === undefined, N); return out;
}

// startsWith
function p19(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.startsWith(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.startsWith(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.startsWith(hit()) === undefined, N); return out;
}

// add
function p20(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.add(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.add(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.add(hit()) === undefined, N); return out;
}

// delete
function p21(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.delete(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.delete(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.delete(hit()) === undefined, N); return out;
}

// get
function p22(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.get(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.get(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.get(hit()) === undefined, N); return out;
}

// has
function p23(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.has(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.has(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.has(hit()) === undefined, N); return out;
}

// set
function p24(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.set(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.set(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.set(hit()) === undefined, N); return out;
}

// push
function p25(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.push(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.push(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.push(hit()) === undefined, N); return out;
}

// splice
function p26(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.splice(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.splice(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.splice(hit()) === undefined, N); return out;
}

// unshift
function p27(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.unshift(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.unshift(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.unshift(hit()) === undefined, N); return out;
}

// join
function p28(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.join(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.join(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.join(hit()) === undefined, N); return out;
}

// fill
function p29(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.fill(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.fill(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.fill(hit()) === undefined, N); return out;
}

// flat
function p30(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.flat(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.flat(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.flat(hit()) === undefined, N); return out;
}

// test
function p31(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.test(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.test(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.test(hit()) === undefined, N); return out;
}

// exec
function p32(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.exec(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.exec(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.exec(hit()) === undefined, N); return out;
}

// toFixed
function p33(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.toFixed(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.toFixed(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.toFixed(hit()) === undefined, N); return out;
}

// toString
function p34(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.toString(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.toString(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.toString(hit()) === undefined, N); return out;
}

// hasOwnProperty
function p35(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.hasOwnProperty(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.hasOwnProperty(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.hasOwnProperty(hit()) === undefined, N); return out;
}

// call
function p36(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.call(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.call(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.call(hit()) === undefined, N); return out;
}

// apply
function p37(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.apply(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.apply(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.apply(hit()) === undefined, N); return out;
}

// bind
function p38(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.bind(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.bind(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.bind(hit()) === undefined, N); return out;
}

// getTime
function p39(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.getTime(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.getTime(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.getTime(hit()) === undefined, N); return out;
}

// setFullYear
function p40(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.setFullYear(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.setFullYear(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.setFullYear(hit()) === undefined, N); return out;
}

// setHours
function p41(): any {
  N = 0; const out: any[] = []; const v: any = undefined; const o: any = { b: null }; try { v.setHours(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.setHours(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.setHours(hit()) === undefined, N); return out;
}

// zzz
function p42(): any {
  N = 0; const out: any[] = []; const v: any = null; const o: any = { b: undefined }; try { v.zzz(hit()); } catch (e: any) { out.push(N, e.name, e.message, e instanceof TypeError); } try { o.b.zzz(boom()); } catch (e: any) { out.push(e.name, e.message, e instanceof TypeError); } out.push(v?.zzz(hit()) === undefined, N); return out;
}

export function probe(): string {
  const out: string[] = [];
  out.push('at' + ' ' + JSON.stringify(p0()));
  out.push('charAt' + ' ' + JSON.stringify(p1()));
  out.push('charCodeAt' + ' ' + JSON.stringify(p2()));
  out.push('codePointAt' + ' ' + JSON.stringify(p3()));
  out.push('concat' + ' ' + JSON.stringify(p4()));
  out.push('endsWith' + ' ' + JSON.stringify(p5()));
  out.push('includes' + ' ' + JSON.stringify(p6()));
  out.push('indexOf' + ' ' + JSON.stringify(p7()));
  out.push('lastIndexOf' + ' ' + JSON.stringify(p8()));
  out.push('localeCompare' + ' ' + JSON.stringify(p9()));
  out.push('match' + ' ' + JSON.stringify(p10()));
  out.push('normalize' + ' ' + JSON.stringify(p11()));
  out.push('padEnd' + ' ' + JSON.stringify(p12()));
  out.push('padStart' + ' ' + JSON.stringify(p13()));
  out.push('repeat' + ' ' + JSON.stringify(p14()));
  out.push('replace' + ' ' + JSON.stringify(p15()));
  out.push('search' + ' ' + JSON.stringify(p16()));
  out.push('slice' + ' ' + JSON.stringify(p17()));
  out.push('split' + ' ' + JSON.stringify(p18()));
  out.push('startsWith' + ' ' + JSON.stringify(p19()));
  out.push('add' + ' ' + JSON.stringify(p20()));
  out.push('delete' + ' ' + JSON.stringify(p21()));
  out.push('get' + ' ' + JSON.stringify(p22()));
  out.push('has' + ' ' + JSON.stringify(p23()));
  out.push('set' + ' ' + JSON.stringify(p24()));
  out.push('push' + ' ' + JSON.stringify(p25()));
  out.push('splice' + ' ' + JSON.stringify(p26()));
  out.push('unshift' + ' ' + JSON.stringify(p27()));
  out.push('join' + ' ' + JSON.stringify(p28()));
  out.push('fill' + ' ' + JSON.stringify(p29()));
  out.push('flat' + ' ' + JSON.stringify(p30()));
  out.push('test' + ' ' + JSON.stringify(p31()));
  out.push('exec' + ' ' + JSON.stringify(p32()));
  out.push('toFixed' + ' ' + JSON.stringify(p33()));
  out.push('toString' + ' ' + JSON.stringify(p34()));
  out.push('hasOwnProperty' + ' ' + JSON.stringify(p35()));
  out.push('call' + ' ' + JSON.stringify(p36()));
  out.push('apply' + ' ' + JSON.stringify(p37()));
  out.push('bind' + ' ' + JSON.stringify(p38()));
  out.push('getTime' + ' ' + JSON.stringify(p39()));
  out.push('setFullYear' + ' ' + JSON.stringify(p40()));
  out.push('setHours' + ' ' + JSON.stringify(p41()));
  out.push('zzz' + ' ' + JSON.stringify(p42()));
  return out.join('\n');
}
