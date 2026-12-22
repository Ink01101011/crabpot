// J105-NG1: console.log / .error / .info / .warn / .debug / .dir of the values of the subset, as Node 26.13.0's
// util.inspect and util.format print them (generic fixture; `.node.*.txt` recorded from Node, never written by hand).
class Foo { a = 2; b = 'x'; }
class Empty {}
class Box { items: number[] = [1, 2]; inner = new Foo(); }
class E {}
class T { toString(): string { return 'T!'; } }
class P { x = 1; }
class Inner { v = [1, { w: 2 }]; }
class Outer { inner = new Inner(); list = [new Inner()]; }

export function probe(): void {
  {
    // i01_fmt_s_object
    console.log('%s', { a: 1 }); console.log('%s|%s', [1, 'x'], new Map([['k', 1]]));
  }
  {
    // i02_fmt_d_i_f
    console.log('%d %d %i %f %d', '42abc', '42', 3.9, '3.5x', 10n); console.log('%i %f', '0x1F', '1e3');
  }
  {
    // i03_fmt_j
    const o: any = { a: [1, 'x'] }; console.log('%j', o); o.me = o; console.log('%j and %j', o, undefined);
  }
  {
    // i04_two_objects
    console.log({ a: 1 }, { b: 2 }); console.log('x', { a: 1 }, 'y', [1]);
  }
  {
    // i05_hundred_keys
    const o: Record<string, number> = {}; for (let i = 0; i < 100; i++) { o['k' + i] = i; } console.log(o);
  }
  {
    // i06_depth3
    console.log({ a: { b: { c: { d: 1 } } } }); console.log([[[[1]]]]);
  }
  {
    // i07_dir_depth_null
    console.dir({ a: { b: { c: { d: { e: 1 } } } } }, { depth: null }); console.dir({ a: { b: { c: 1 } } }, { depth: 0 });
  }
  {
    // i08_negzero
    console.log([-0, 0, -1.5], { z: -0 }); console.log(-0);
  }
  {
    // i09_holes
    const a: number[] = new Array(3); a[2] = 1; console.log(a); const b: number[] = new Array(5); b[1] = 7; console.log(b);
  }
  {
    // i10_map_set
    console.log(new Map([['a', 1]])); console.log(new Set([1, 'x'])); console.log({ m: new Map(), s: new Set() }); console.log(new Map([[{ k: 1 }, [1, 2]]]));
  }
  {
    // i11_class_fields
    console.log(new Foo()); console.log(new Empty()); console.log([new Foo()], new Box()); console.dir(new Box(), { depth: 0 });
  }
  {
    // i12_symbol
    console.log(Symbol('x')); console.log([Symbol('y'), Symbol()]);
  }
  {
    // i13_getter
    const o = { x: 1, y: 2 }; console.log(o, Object.keys(o).length);
  }
  {
    // i15_undefined
    console.log([undefined, null], { a: undefined, b: null });
  }
  {
    // i16_quotes
    console.log(["it's", 'say "hi"', 'both \' and "', 'all \' " `', 'plain']); console.log("it's");
  }
  {
    // i17_long_string
    console.log({ text: 'line one of the text that is long\nline two of the text that is long\nend' });
  }
  {
    // i18_group_numbers
    const xs: number[] = []; for (let i = 0; i < 30; i++) { xs.push(i * 7); } console.log(xs); console.log(['alpha', 'b', 'gamma', 'd', 'epsilon', 'f', 'g', 'h']);
  }
  {
    // i19_more_items
    const xs: number[] = []; for (let i = 0; i < 120; i++) { xs.push(i); } console.log(xs);
  }
  {
    // i20_circular
    const o: any = { a: 1 }; o.self = o; console.log(o); const p: any = { q: { r: {} } }; p.q.r.back = p.q; console.log(p);
  }
  {
    // i21_quoted_keys
    console.log({ 'a-b': 1, '1': 2, ok_1: 3, 'has space': 4, '': 5 });
  }
  {
    // i22_regexp_date
    console.log({ r: /a+/g, d: new Date(0) }); console.log(/x/i, new Date(Number.NaN));
  }
  {
    // i23_mixed_nested
    console.log({ list: [1, 2, { deep: [3, 4] }], name: 'n', flag: true, n: null });
  }
  {
    // i24_fmt_misc
    console.log('%c styled %% %o %O %x', 'color: red', 'str', { a: 1 }); console.log('a%', 1); console.log('%s');
  }
  {
    // i25_wide_object
    console.log({ alpha: 'aaaaaaaaaaaaaaaa', beta: 'bbbbbbbbbbbbbbbbbb', gamma: 'cccccccccccccccc', delta: 'dddd' });
  }
  {
    // i26_error_stream
    console.error({ e: 1 }); console.warn([1, 2]); console.info({ i: 1 }); console.debug({ d: 1 });
  }
  {
    // i27_weak
    console.log(new WeakSet(), new WeakMap());
  }
  {
    // i29_match
    console.log(/a(b)/.exec('xab'));
  }
  {
    // i30_bigint_nested
    console.log([1n, -0, 2.5], new Map([[1n, -0]]));
  }
  {
    // i31_empty_things
    console.log({}, [], new Map(), new Set(), new E());
  }
  {
    // i32_escaped_strings
    console.log(['a\nb', 'tab\there', 'back\\slash', '\u0001', '\u00e9']);
  }
  {
    // i33_fmt_s_prims
    console.log('%s %s %s %s %s %s', 1.5, -0, 10n, null, undefined, true); console.log('%s|%s', new T(), new P());
  }
  {
    // i34_noargs
    console.log(); console.log(1, 2, 3); console.log('%s');
  }
  {
    // i35_nested_arrays_long
    console.log({ rows: [['aaaaaaaaaa', 'bbbbbbbbbb', 'cccccccccc'], ['dddddddddd', 'eeeeeeeeee', 'ffffffffff']] });
  }
  {
    // i36_dir_string
    console.dir('str'); console.dir(5); console.dir(['x']);
  }
  {
    // i37_group_mixed
    console.log([1, 'two', 3, 'four', 5, 'six', 7, 'eight']);
  }
  {
    // i38_spread_call
    const args = ['a', { b: 1 }]; console.log('X', ...args); console.error('E', ...[1, 2]);
  }
  {
    // i39_non_ascii_group
    console.log(['ä', 'b', 'c', 'd', 'e', 'f', 'g']);
  }
  {
    // i40_non_ascii_small
    console.log(['ä', 'ö'], { 'ключ': 'значение' });
  }
  {
    // i42_array_of_objects
    const xs = []; for (let i = 0; i < 8; i++) { xs.push({ id: i, name: 'item' + i }); } console.log(xs);
  }
  {
    // i43_map_deep
    console.log(new Map([['a', new Map([['b', new Map([['c', new Map([['d', 1]])]])]])]])); console.log(new Set([[1, [2, [3, [4]]]]]));
  }
  {
    // i44_wide_nested
    console.log({ first: { alpha: 'aaaaaaaaaaaa', beta: 'bbbbbbbbbbbb', gamma: 'cccccccccccc' }, second: [ 'dddddddddddd', 'eeeeeeeeeeee', 'ffffffffffff', 'gggggggggggg' ] });
  }
  {
    // i45_key_order
    console.log({ b: 1, '2': 'two', a: 2, '1': 'one', '-1': 'neg', '01': 'lead' });
  }
  {
    // i46_fmt_s_nested
    console.log('%s', { a: { b: 1 }, c: [1, [2]] }); console.log('%s', [[1, [2, [3]]]]); console.log('%O', { a: { b: { c: { d: 1 } } } });
  }
  {
    // i47_long_lines_array
    console.log(['a long piece of text number one that is long', 'a long piece of text number two that is long', 'three']);
  }
  {
    // i48_numbers_grouped_float
    const xs: number[] = []; for (let i = 0; i < 26; i++) { xs.push(i / 4 - 2); } console.log(xs); console.log([1n, 22n, 333n, 4444n, 5n, 6n, 7n]);
  }
  {
    // i49_dir_options
    const deep = { a: { b: { c: { d: { e: { f: 1 } } } } } }; console.dir(deep, { depth: 1 }); console.dir([1, 2, 3, 4, 5], { maxArrayLength: 2 }); console.dir('x'.repeat(30), { maxStringLength: 5 }); console.dir({ a: 1, b: 2 }, { breakLength: 3 }); console.dir({ a: { b: { c: 1 } } }, { compact: 1 });
  }
  {
    // i50_string_long_top
    console.log(['first line of text\nsecond line of text\nthird line here, quite a long one']); console.log({ s: 'x'.repeat(100) });
  }
  {
    // i51_latin_group
    console.log(['ä', 'bé', 'çcc', 'Ødd', 'ſ', 'ƒƒ', 'ɏ', 'x', 'ÿÿÿÿ']); console.log([1, 2, 3, 4, 5, 6, 7].map((n) => 'Ä'.repeat(n)));
  }
  {
    // i52_dir_odd_options
    const v = { a: { b: { c: { d: 1 } } } };
    console.dir(v, 5 as never); console.dir(v, 'depth' as never); console.dir(v, [0] as never); console.dir(v, null as never); console.dir(v, true as never); console.dir(v, { depth: undefined }); console.dir(v, { colors: undefined }); console.dir(v, { unknownKey: 1 } as never);
  }
  {
    // i54_fmt_matrix
    console.log('%s|%s|%s|%s|%s|%s', 'str', true, null, undefined, [1, 'a'], { k: { j: 1 } });
    console.log('%d|%d|%d|%d|%d|%d|%d', '12.5', true, null, undefined, [], [3], {});
    console.log('%i|%i|%i|%i|%i', 3.99, -3.99, '  42px', 'x', 1e21);
    console.log('%f|%f|%f|%f', '1.5e2abc', -0, 'abc', [2.5]);
    console.log('%j|%j|%j|%j|%j', 'str', 5, [1, { a: undefined }], undefined, { n: null });
    console.log('%o|%O|%O|%O', 'str', 'str', 5, [1, [2, [3, [4]]]]);
    console.log('%s %s', 'only one');
    console.log('a %x b %', 1, 2);
    console.log('%%', '%%');
    console.log('%s%s%s', 'a', 'b', 'c', 'd', { e: 1 });
    console.log('%c%s', 'css', 'after css');
    console.log('100%');
    console.log('%', 1);
    console.log('%s', -0, '%s', 5n);
    console.log(5, '%s', 'x');
    console.error('%d items', 3);
  }
  {
    // i55_value_matrix
    console.log([NaN, Infinity, -Infinity, 1e21, 1e-7, 0.1 + 0.2, -5, 123456789]);
    console.log(["it's `x`", 'a\'b"c`d', "${x}'\"", '\x7f\x9f', '\ud800']);
    console.log({ "it's": 1, 'a"b': 2, '': 3, ' ': 4, 'ä': 5, _ok: 6, $d: 7 });
    console.log(new Set([{ a: 1 }, [2], new Set([3])]), new Map([[[1], { x: new Map([[1, 2]]) }]]));
    console.log(new Outer());
    console.log([[1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12], [13, 14]]);
    console.log(['apple', 'banana', 'cherry', 'date', 'elderberry', 'fig', 'grape', 'honeydew', 'kiwi', 'lemon', 'mango', 'nectarine', 'orange', 'papaya', 'quince', 'raspberry']);
    console.log([-1, 20, -300, 4000, -50000, 600000, -7000000, 8, 9, 10]);
    const sparse: number[] = new Array(10); sparse[1] = 1; sparse[5] = 5; sparse[9] = 9; console.log(sparse);
    console.log({ a: [], b: {}, c: new Map(), d: '', e: 0, f: false });
    console.log([undefined, null, true, false, 0n, -0, '', ' ']);
    const big: Record<string, string> = {}; for (let i = 0; i < 26; i++) { big[String.fromCharCode(97 + i)] = 'v' + i; } console.log(big);
    console.log({ nested: { deeper: { deepest: { gone: 1 } }, arr: [[[[0]]]] } });
    const m = new Map<string, number>(); for (let i = 0; i < 8; i++) { m.set('key' + i, i); } console.log(m);
    console.log([1.5, 22.25, 333.125, 4, 5, 6, 7], [1n, 2, 3n, 4, 5, 6, 7]);
  }
}
