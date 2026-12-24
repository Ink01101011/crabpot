const id = x => x;
class K { constructor() { this.a = 1 } }
class KT { toString() { return 'kt' } }
function nn_obj() { const k = {}; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_obj() { const k = {}; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_obja() { const k = { a: 1 }; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_obja() { const k = { a: 1 }; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_ts() { const k = { toString() { throw new Error('ran') } }; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_ts() { const k = { toString() { throw new Error('ran') } }; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_tp() { const k = { [Symbol.toPrimitive]() { throw new Error('ran') } }; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_tp() { const k = { [Symbol.toPrimitive]() { throw new Error('ran') } }; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_arr() { const k = [1, 2]; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_arr() { const k = [1, 2]; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_k() { const k = new K(); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_k() { const k = new K(); try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_kt() { const k = new KT(); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_kt() { const k = new KT(); try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_nul() { const k = null; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_nul() { const k = null; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_und() { const k = undefined; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_und() { const k = undefined; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_num() { const k = 1.5; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_num() { const k = 1.5; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_neg0() { const k = -0; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_neg0() { const k = -0; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_bool() { const k = true; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_bool() { const k = true; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_str() { const k = 'q'; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_str() { const k = 'q'; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_sym() { const k = Symbol('s'); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_sym() { const k = Symbol('s'); try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_big() { const k = 10n; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_big() { const k = 10n; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_fn() { const k = id; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_fn() { const k = id; try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_err() { const k = new Error('m'); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_err() { const k = new Error('m'); try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nn_sub() { const k = Object.create({ toString() { return 'x' } }); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nu_sub() { const k = Object.create({ toString() { return 'x' } }); try { id(undefined)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function n_order() { const l = []; const f = (n, v) => { l.push(n); return v }; try { f('o', null)[f('k', { toString() { l.push('ts'); return 'z' } })] = f('v', 1) } catch (e) { l.push(e.message) } return l }
function n_comp() { try { id(null)[{}] += 1 } catch (e) { return e.message } }
function nr_obj() { const k = {}; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_obja() { const k = { a: 1 }; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_ts() { const k = { toString() { throw new Error('ran') } }; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_tp() { const k = { [Symbol.toPrimitive]() { throw new Error('ran') } }; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_arr() { const k = [1, 2]; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_k() { const k = new K(); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_kt() { const k = new KT(); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_nul() { const k = null; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_und() { const k = undefined; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_num() { const k = 1.5; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_neg0() { const k = -0; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_bool() { const k = true; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_str() { const k = 'q'; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_sym() { const k = Symbol('s'); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_big() { const k = 10n; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_fn() { const k = id; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_err() { const k = new Error('m'); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nr_sub() { const k = Object.create({ toString() { return 'x' } }); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nn_eterr() { const k = new TypeError('t'); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nr_eterr() { const k = new TypeError('t'); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nn_ename() { const k = Object.assign(new Error('m'), { name: 'N' }); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nr_ename() { const k = Object.assign(new Error('m'), { name: 'N' }); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nn_emsg() { const k = new Error(); try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nr_emsg() { const k = new Error(); try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nn_fdecl() { const k = function q(a) { return a }; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nr_fdecl() { const k = function q(a) { return a }; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function nn_cls() { const k = K; try { id(null)[k] = 1; return 'no' } catch (e) { return [e.name, e.message] } }
function nr_cls() { const k = K; try { return id(null)[k] } catch (e) { return [e.name, e.message] } }
function js(n, f) { try { const v = f(); return n + ' ' + (v === undefined ? 'undefined' : JSON.stringify(v)); } catch (e) { return n + ' THROW ' + e.name + ': ' + e.message; } }
export function probe() { return [js('nn_obj', nn_obj), js('nu_obj', nu_obj), js('nn_obja', nn_obja), js('nu_obja', nu_obja), js('nn_ts', nn_ts), js('nu_ts', nu_ts), js('nn_tp', nn_tp), js('nu_tp', nu_tp), js('nn_arr', nn_arr), js('nu_arr', nu_arr), js('nn_k', nn_k), js('nu_k', nu_k), js('nn_kt', nn_kt), js('nu_kt', nu_kt), js('nn_nul', nn_nul), js('nu_nul', nu_nul), js('nn_und', nn_und), js('nu_und', nu_und), js('nn_num', nn_num), js('nu_num', nu_num), js('nn_neg0', nn_neg0), js('nu_neg0', nu_neg0), js('nn_bool', nn_bool), js('nu_bool', nu_bool), js('nn_str', nn_str), js('nu_str', nu_str), js('nn_sym', nn_sym), js('nu_sym', nu_sym), js('nn_big', nn_big), js('nu_big', nu_big), js('nn_fn', nn_fn), js('nu_fn', nu_fn), js('nn_err', nn_err), js('nu_err', nu_err), js('nn_sub', nn_sub), js('nu_sub', nu_sub), js('n_order', n_order), js('n_comp', n_comp), js('nr_obj', nr_obj), js('nr_obja', nr_obja), js('nr_ts', nr_ts), js('nr_tp', nr_tp), js('nr_arr', nr_arr), js('nr_k', nr_k), js('nr_kt', nr_kt), js('nr_nul', nr_nul), js('nr_und', nr_und), js('nr_num', nr_num), js('nr_neg0', nr_neg0), js('nr_bool', nr_bool), js('nr_str', nr_str), js('nr_sym', nr_sym), js('nr_big', nr_big), js('nr_fn', nr_fn), js('nr_err', nr_err), js('nr_sub', nr_sub), js('nn_eterr', nn_eterr), js('nr_eterr', nr_eterr), js('nn_ename', nn_ename), js('nr_ename', nr_ename), js('nn_emsg', nn_emsg), js('nr_emsg', nr_emsg), js('nn_fdecl', nn_fdecl), js('nr_fdecl', nr_fdecl), js('nn_cls', nn_cls), js('nr_cls', nr_cls)].join('\n'); }
