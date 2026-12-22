// J105-NG2: URL and URLSearchParams, one function per probe (the probes of the J105-NG2 report). Node's answers
// (`url.node.txt`) were recorded once by Node v26.13.0 with `record.mjs` and are never edited.

// p01_basic
export function p01(): unknown[] {
  const out: unknown[] = [];
  const u = new URL("http://user:pw@EXAMPLE.com:80/a/../b?x=1#h");
  out.push(u.href, u.origin, u.protocol, u.username, u.password, u.host, u.hostname, u.port, u.pathname, u.search, u.hash);
  out.push(String(u), `${u}`, u.toString(), u.toJSON(), JSON.stringify(u), JSON.stringify({ u }));
  out.push(typeof URL, typeof URL.canParse, typeof URL.parse, URL.canParse("a:b"), URL.canParse("nope"), URL.parse("nope"));
  const p = URL.parse("https://a.b/c");
  out.push(p === null ? "null" : p.href);
  try { new URL(""); } catch (e) { const x = e as Error & { code: string; input: string }; out.push(x.name, x.message, x.code, x.input, String(x), x instanceof TypeError, Object.keys(x)); }
  try { new URL("a", "b"); } catch (e) { const x = e as Error & { code: string; input: string; base: string }; out.push(x.code, x.input, x.base, Object.keys(x)); }
  try { URL("http://a" as never); } catch (e) { out.push((e as Error).name, (e as Error).message); }
  out.push(Object.keys(u), u.searchParams === u.searchParams, typeof u);
  return out;
}

// p01b_error_json
export function p01b(): unknown[] {
  try { new URL(""); } catch (e) { return [JSON.stringify(e)]; }
  return [];
}

// p02_relative
export function p02(): unknown[] {
  const b = "http://h/a/b/c?q#f";
  return ["../x", "./", "..", "/..//x", "?z", "#z", "", "//o/p", "g;x=1/../y", "%2e%2E/k"].map((r) => new URL(r, b).href);
}

// p03_file
export function p03(): unknown[] {
  return ["file:///C:/a/../..", "file:c:\\x\\y", "file://localhost/etc", "file://HOST/share", "file:///x/%2e%2e/y", "file:", "file:?q#h"].map((s) => { const u = new URL(s); return [u.href, u.host, u.pathname, u.origin]; });
}

// p04_nonspecial
export function p04(): unknown[] {
  return ["foo://a/b c", "foo:a b ?q", "foo:/.//p", "web+demo:/.//x/", "sc://ñ/", "sc://a%/", "foo://[::1]:9/", "mailto:A@B.c", "data:text/plain,a b"].map((s) => { const u = new URL(s); return [u.href, u.host, u.pathname, u.origin, u.protocol]; });
}

// p05_whitespace
export function p05(): unknown[] {
  return [" \t http://a/b\nc \u0001", "http://exa\nmple.com/\tx", "  http://a  "].map((s) => new URL(s).href);
}

// p06_normalise
export function p06(): unknown[] {
  const u = new URL("HTTP://EXAMPLE.com:80/");
  const v = new URL("https://Example.COM:443/x"), w2 = new URL("http://example.com:8080");
  return [u.href, u.port, u.host, v.href, v.port, w2.port, w2.host, new URL("ws://a:80").href, new URL("ftp://a:21/").href];
}

// p07_ipv4
export function p07(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["http://0x7f.1/", "http://127.1", "http://0177.0.0.1", "http://4294967295", "http://2130706433/x", "http://1.2.3.4.5", "http://foo.09", "http://256.1.1.1", "http://0x"]) {
    try { out.push(new URL(s).hostname); } catch (e) { out.push((e as Error).message); }
  }
  return out;
}

// p08_ipv6
export function p08(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["http://[::1]", "http://[0:0:0:0:0:0:0:1]/", "http://[1:0:0:2:0:0:0:3]/", "http://[::ffff:1.2.3.4]/", "http://[FFFF::A]:8/", "http://[1::2::3]/", "http://[::1.2.3]/"]) {
    try { const u = new URL(s); out.push(u.host, u.hostname); } catch (e) { out.push((e as Error).message); }
  }
  return out;
}

// p09_idna
export function p09(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["http://bücher.de", "http://BÜCHER.de/", "http://bu\u0308cher.de", "http://ß.de", "http://ς.gr", "http://ａｂｃ.com", "http://a。b", "http://例え.テスト", "http://пример.рф", "http://ⅷ.com", "http://\u00ad.com", "http://\u0301a.com", "http://xn--bcher-kva.de", "http://xn--a", "http://é.xn--a", "http://%C3%BC.de", "http://%FF.de"]) {
    try { out.push(new URL(s).hostname); } catch (e) { out.push((e as Error).message); }
  }
  return out;
}

// p10_idna_refused
export function p10(): unknown[] {
  return [new URL("http://עברית.com").hostname];
}

// p11_forbidden
export function p11(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["http://a b/", "http://a<b/", "http://a^b/", "http://a%25b/", "http://a|b/", "sc://a b/", "sc://\u0000/", "http://a!$&'()*+,;=b/"]) {
    out.push(URL.canParse(s));
  }
  return out;
}

// p12_empty
export function p12(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["", " ", "http://", "http:", "a", ":"]) {
    try { out.push(new URL(s).href); } catch (e) { const x = e as Error & { code: string; input: string }; out.push(x.name, x.message, x.code, x.input); }
  }
  return out;
}

// p13_canparse
export function p13(): unknown[] {
  return [URL.canParse("a:b"), URL.canParse("a"), URL.canParse("a", "http://x/"), URL.canParse("a", "b"), URL.canParse("http://x", undefined), URL.canParse("//x", "https://y")];
}

// p14_parse
export function p14(): unknown[] {
  const a = URL.parse("nope"), b = URL.parse("x", "http://h/a/"), c = URL.parse("http://h", "nope");
  return [a, b === null ? null : b.href, c];
}

// p15_append_href
export function p15(): unknown[] {
  const u = new URL("http://h/p?x=1#f");
  u.searchParams.append("y", "a b&c");
  const sp = u.searchParams;
  sp.append("z", "é");
  return [u.href, u.search, sp.toString(), String(sp), sp.size];
}

// p16_search_setter
export function p16(): unknown[] {
  const u = new URL("http://h/");
  const sp = u.searchParams;
  u.search = "?a=1 2";
  const r1 = [u.href, sp.get("a")];
  u.search = "b=3";
  const r2 = [u.href, sp.get("a"), sp.get("b")];
  u.search = "";
  return [r1, r2, u.href, sp.size];
}

// p17_tojson
export function p17(): unknown[] {
  const u = new URL("http://h/a b?c d#e f");
  return [JSON.stringify(u), JSON.stringify([u, { u }]), u.toJSON(), `${u}`, "" + u, u.toString()];
}

// p18_setters
export function p18(): unknown[] {
  const u = new URL("http://u:p@h.com:8/a/b?c=d#e");
  const out: unknown[] = [];
  u.protocol = "https"; out.push(u.href);
  u.username = "a b@c"; out.push(u.href);
  u.password = "p:w"; out.push(u.href);
  u.host = "x.org:9"; out.push(u.href);
  u.hostname = "y.org:1"; out.push(u.href);
  u.port = "443abc"; out.push(u.href);
  u.port = ""; out.push(u.href);
  u.pathname = "x y/../z"; out.push(u.href);
  u.hash = "#h i"; out.push(u.href);
  u.hash = ""; out.push(u.href);
  u.protocol = "foo"; out.push(u.href);
  u.href = "foo:bar"; out.push(u.href, u.origin);
  try { u.href = "nope"; } catch (e) { out.push((e as Error).message); }
  return out;
}

// p19_readonly
export function p19(): unknown[] {
  const u = new URL("http://h/");
  const out: unknown[] = [];
  try { (u as unknown as { origin: string }).origin = "x"; } catch (e) { out.push((e as Error).name, (e as Error).message); }
  try { (u as unknown as { searchParams: string }).searchParams = "x"; } catch (e) { out.push((e as Error).message); }
  out.push(u.href);
  return out;
}

// p20_params_ctor
export function p20(): unknown[] {
  const a = new URLSearchParams("?a=1&b=2&a=3");
  const b = new URLSearchParams([["x", "1"], ["y", "2"]]);
  const c = new URLSearchParams({ p: "1", q: "2" });
  const d = new URLSearchParams(a);
  const e = new URLSearchParams();
  const f = new URLSearchParams("a+b=c+d&%zz=%41&x&=y&&");
  return [a.toString(), b.toString(), c.toString(), d.toString(), e.toString(), f.toString(), d === a, a.getAll("a"), a.size];
}

// p21_params_methods
export function p21(): unknown[] {
  const s = new URLSearchParams("z=1&a=2&z=0&b=3");
  const out: unknown[] = [];
  out.push(s.get("z"), s.get("nope"), s.has("a"), s.has("q"), s.getAll("z"));
  s.set("z", "9"); out.push(s.toString());
  s.delete("a"); out.push(s.toString());
  s.append("a", "x"); s.sort(); out.push(s.toString());
  return out;
}

// p22_params_iter
export function p22(): unknown[] {
  const s = new URLSearchParams("a=1&b=2&a=3");
  const out: unknown[] = [];
  for (const [k, v] of s) out.push(k + "=" + v);
  out.push([...s.keys()], [...s.values()], [...s.entries()], Array.from(s));
  const seen: string[] = [];
  s.forEach((v, k) => { seen.push(k + ":" + v); });
  out.push(seen);
  return out;
}

// p23_params_bad_pairs
export function p23(): unknown[] {
  const out: unknown[] = [];
  for (const init of [[["a"]], [["a", "b", "c"]], [1]] as unknown as string[][][]) {
    try { new URLSearchParams(init as unknown as string[][]); } catch (e) { const x = e as Error & { code: string }; out.push(x.name, x.message, x.code); }
  }
  return out;
}

// p24_sort_units
export function p24(): unknown[] {
  const s = new URLSearchParams("z=1&a=2&z=0&\uFFFD=1&\u{1F600}=2&\uFF61=3&A=4");
  s.sort();
  return [s.toString(), [...s.keys()]];
}

// p25_url_params_sort_empty
export function p25(): unknown[] {
  const u = new URL("http://a/?");
  u.searchParams.sort();
  const v = new URL("http://a/?b=1&a=2");
  v.searchParams.delete("b"); v.searchParams.delete("a");
  const w2 = new URL("a:b c ?q");
  w2.searchParams.delete("q");
  return [u.href, v.href, w2.href, w2.pathname];
}

// p26_href_resets_params
export function p26(): unknown[] {
  const u = new URL("http://a/");
  const s = u.searchParams;
  u.href = "http://b/?x=1&y";
  return [s.get("x"), s.get("y"), s === u.searchParams, s.size];
}

// p27_typeof_alias
export function p27(): unknown[] {
  const U = URL as unknown as { parse?: (s: string) => URL | null; canParse?: unknown };
  const out: unknown[] = [typeof URL, typeof URLSearchParams, typeof U.parse, typeof U.canParse, URL === URL];
  if (typeof U.parse === "function") { const r = U.parse("http://x/y") ?? 2; out.push(typeof r === "number" ? r : (r as URL).pathname); out.push(U.parse("bad") ?? 2); }
  return out;
}

// p28_call_without_new
export function p28(): unknown[] {
  const out: unknown[] = [];
  try { (URLSearchParams as unknown as () => void)(); } catch (e) { out.push((e as Error).name, (e as Error).message); }
  try { new URL(); } catch (e) { const x = e as Error & { code: string }; out.push(x.message, x.code); }
  return out;
}

// p29_origin
export function p29(): unknown[] {
  return ["blob:https://a.com:8/x", "blob:file:///x", "blob:x", "javascript:alert(1)", "https://a:443/", "ftp://a:21", "file:///x", "ws://h:81/"].map((s) => new URL(s).origin);
}

// p30_userinfo
export function p30(): unknown[] {
  return ["http://a@b@c/", "http://a:b:c@d/", "http://%40@a/", "http://:@a/", "http://@a/", "http://a:@b/"].map((s) => { const u = new URL(s); return [u.href, u.username, u.password]; });
}

// p31_unicode_path
export function p31(): unknown[] {
  const u = new URL("http://a/\u00e9 \ud83d\ude00?\u00e9 '#\u00e9 `");
  const v = new URL("http://a/\ud800x?\udc00#\ud800");
  return [u.pathname, u.search, u.hash, v.href];
}

// p32_keys_props
export function p32(): unknown[] {
  const u = new URL("http://a/");
  const s = u.searchParams;
  return [Object.keys(u), Object.keys(s), (u as unknown as { foo: unknown }).foo === undefined, typeof u, typeof s];
}

// p33_schema_guards
const backslashInAuthority = /^[^:]*:[/\\\t\n\r]*[^/\\?#]*\\/;
function canParseURL(input: string): boolean {
  try {
    if (typeof URL !== "undefined" && typeof URL.canParse === "function") return URL.canParse(input);
    new URL(input);
    return true;
  } catch {
    return false;
  }
}
function parseURLObject(trimmed: string): URL | number {
  if (trimmed.includes("\\") && backslashInAuthority.test(trimmed)) return 1;
  try {
    if (typeof URL !== "undefined") {
      const URLStatic = URL as typeof URL & { parse?: (input: string) => URL | null };
      if (typeof URLStatic.parse === "function") return URLStatic.parse(trimmed) ?? 2;
    }
    return new URL(trimmed);
  } catch {
    return 2;
  }
}
export function p33(): unknown[] {
  const out: unknown[] = [];
  for (const s of ["https://example.com", "http:example.com", "not a url", "https://a.com\\@b.com", "mailto:x@y.z", "HTTPS://EX.com:443/p?q#h"]) {
    const r = parseURLObject(s);
    out.push(canParseURL(s), typeof r === "number" ? r : [r.href, r.hostname, r.protocol.endsWith(":") ? r.protocol.slice(0, -1) : r.protocol]);
  }
  return out;
}

// p34_query_set_chars
export function p34(): unknown[] {
  return [new URL("http://a/?^`{}|\"<> '").search, new URL("foo://a/?'").search, new URL("http://a/#^`{}|\"<> '").hash, new URL("http://a/^`{}|\"<>").pathname];
}

// p35_opaque_space
export function p35(): unknown[] {
  const u = new URL("a:b c #c");
  u.hash = "";
  const v = new URL("a:b  ?q#h");
  v.search = "";
  return [new URL("a:b c ?x").href, new URL("a:b c d").href, u.href, v.href, v.pathname];
}

// p36_params_object_order
export function p36(): unknown[] {
  return [new URLSearchParams({ b: "1", "2": "x", a: "2", "1": "y" }).toString(), new URLSearchParams({ a: 1, b: undefined, c: null } as unknown as Record<string, string>).toString(), new URLSearchParams(new Map([["k", "v"]]) as unknown as string[][]).toString()];
}

// p37_params_non_ascii_init
export function p37(): unknown[] {
  return [new URLSearchParams("é%zz%2B").toString(), new URLSearchParams("\uff61 %%C3%A9~A").toString(), new URLSearchParams("é=%C3%A9").get("é"), new URLSearchParams("\u{1F600}%41=1").toString()];
}

// p38_set_missing_value
export function p38(): unknown[] {
  const s = new URLSearchParams("a=1");
  s.set("b", "2");
  return [s.toString()];
}

// p39_set_undefined
export function p39(): unknown[] {
  const s = new URLSearchParams("a=1");
  s.set("b", undefined as unknown as string);
  return [s.toString()];
}

// p40_has_delete_value
export function p40(): unknown[] {
  const s = new URLSearchParams("a=1&a=2&b=3") as unknown as { has(n: string, v?: string): boolean; delete(n: string, v?: string): void; toString(): string };
  const h = [s.has("a", "3"), s.has("a", "2")];
  s.delete("a", "2");
  return [h, s.toString()];
}

// p41_port_edges
export function p41(): unknown[] {
  const out: unknown[] = [];
  for (const p of ["99999", "0000080", "abc", "8080abc", "-1", " 8"]) { const u = new URL("http://a/"); u.port = p; out.push(u.href); }
  const f = new URL("file:///x"); f.port = "8"; f.username = "u"; out.push(f.href);
  return out;
}

// p42_host_setter_edges
export function p42(): unknown[] {
  const out: unknown[] = [];
  for (const h of ["", "b.com:80x", "[::1]:9", "a b", "x.org:", "é.com"]) { const u = new URL("http://a:1/"); u.host = h; out.push(u.href); }
  const f = new URL("file://h/x"); f.host = "localhost"; out.push(f.href);
  const n = new URL("foo://h/x"); n.hostname = ""; out.push(n.href);
  const o = new URL("foo:op"); o.host = "x"; o.pathname = "y"; out.push(o.href);
  return out;
}

// p43_template_eq
export function p43(): unknown[] {
  const u = new URL("http://a/b");
  return [u + "!", `${u}?`, (u as unknown as string) == "http://a/b", String(u) === "http://a/b", [u].join(",")];
}

// p44_numbers_as_input
export function p44(): unknown[] {
  const out: unknown[] = [];
  for (const x of [5, true, null] as unknown as string[]) { try { new URL(x); } catch (e) { const y = e as Error & { input: unknown }; out.push(y.input, typeof y.input); } }
  out.push(new URL(1 as unknown as string, "http://h/").href);
  return out;
}

// p45_instanceof
export function p45(): unknown[] {
  const u: unknown = new URL("http://a/"), s: unknown = new URLSearchParams("a=1"), o: unknown = { href: "x" };
  return [u instanceof URL, s instanceof URL, s instanceof URLSearchParams, o instanceof URL, (u as URL).searchParams instanceof URLSearchParams, "http://a/" instanceof URL];
}

// p46_map_has_two
export function p46(): unknown[] {
  const m = new Map([["a", 1]]) as unknown as { has(k: string, v?: string): boolean; delete(k: string, v?: string): boolean };
  const s = new Set(["a"]) as unknown as { has(k: string, v?: string): boolean };
  const r = [m.has("a", "zz"), s.has("a", "q"), m.has("b", "a")];
  r.push(m.delete("a", "zz"));
  return r;
}

// p47_typed_sort_neighbour
export function p47(): unknown[] {
  const a = [3, 1, 2]; a.sort();
  const m = new Map([["x", 1]]);
  return [a, [...m.keys()], [...m.values()], [...m.entries()], m.get("x"), m.has("x")];
}

// p48_delete_answer
export function p48(): unknown[] {
  const s = new URLSearchParams("a=1&b=2");
  const r = s.delete("a");
  const out: unknown[] = [r, typeof r, typeof s.delete("b"), s.delete("zz") === undefined, String(s.delete("q"))];
  if (!s.delete("x")) out.push("falsy");
  return out;
}

// p49_delete_bool_paths
export function p49(): unknown[] {
  const s = new URLSearchParams("a=1&b=2&c=3");
  const out: unknown[] = [];
  out.push("" + s.delete("a"), `${s.delete("b")}`, s.delete("c") === false, s.delete("d") == null, s.delete("e") ? 1 : 2, !s.delete("f"), s.delete("g") || "or", s.delete("h") ?? "nullish");
  const flags: boolean[] = [];
  flags.push(s.delete("i") as unknown as boolean);
  out.push(flags, JSON.stringify({ d: s.delete("j") }), [s.delete("k")].length, Number(s.delete("l")));
  return out;
}

// p50_sort_answer
export function p50(): unknown[] {
  const s = new URLSearchParams("b=1&a=2");
  const r = s.sort() as unknown;
  const out: unknown[] = [r === undefined, typeof r, String(s.sort()), s.toString()];
  const g = s as unknown as { sort(): unknown };
  out.push(g.sort() ?? "none");
  return out;
}

// J105-NG2X: the J105-NG2R findings, one function each (B1, B2, M1, M2 with m4, m2).

// p53_sort_result_as_array (B1: the result is not an array, so reading it throws Node's catchable TypeError)
export function p53(): unknown[] {
  const p = new URLSearchParams("b=1&a=2");
  const out: unknown[] = [];
  try { out.push((p.sort() as unknown as string[]).length); } catch (e) { out.push((e as Error).name, (e as Error).message); }
  try { out.push((p.sort() as any)[0]); } catch (e) { out.push((e as Error).message); }
  const xs = [3, 1, 2];
  out.push(xs.sort().length, p.toString());
  return out;
}

// p54_sort_result_method (B1: a method of the result; the subset refuses a builtin method on undefined)
export function p54(): unknown[] {
  const p = new URLSearchParams("b=1&a=2");
  try { return [(p.sort() as any).join(",")]; } catch (e) { return [(e as Error).message]; }
}

// p55_delete_result (B1: `delete` answers undefined, not a boolean, on a URLSearchParams)
export function p55(): unknown[] {
  const p: any = new URLSearchParams("a=1&b=2");
  const m = new Map([["a", 1]]);
  return [String(p.delete("a")), `${p.delete("b")}`, p.delete("c") + "", [p.delete("d")].length, String(m.delete("a")), m.delete("a") + ""];
}

// p56_record_keys_collide (B2: record keys equal after USVString conversion keep one entry, the last value)
export function p56(): unknown[] {
  const o: any = {};
  o["\ud800"] = "a";
  o["\udc00"] = "b";
  o["x"] = "c";
  const p = new URLSearchParams(o);
  return [p.toString(), p.size];
}

// p57_set_arity (M1: one argument throws ERR_MISSING_ARGS; an explicit undefined is written)
export function p57(): unknown[] {
  const p: any = new URLSearchParams("a=1");
  const out: unknown[] = [];
  try { p.set("x"); } catch (e) { const x = e as Error & { code: string }; out.push(x.name, x.message, x.code); }
  p.set("b", undefined);
  out.push(p.toString());
  const m = new Map<string, unknown>();
  out.push((m as any).set("k") === m, m.has("k"), m.get("k") === undefined);
  return out;
}

// p58_iterable_inits (M1: Node's init algorithm: any iterable of pairs, else a record of own enumerable keys)
class C { f = 1; g = "two"; }
export function p58(): unknown[] {
  const out: unknown[] = [];
  const inits: unknown[] = [new Set([["a", "1"], ["b", "2"]]), [["g", "1"], new Set(["x", "y"])], new Map([["h", "2"]]).entries(), new C(), [new Map([["k", "v"], ["k2", "v2"]])], null, new URL("http://h/?q=1"), new Map([["m", "1"]])];
  for (const init of inits) out.push(new URLSearchParams(init as any).toString());
  for (const bad of [[new Set(["a"])], [["a", "1"], "ab"], [["a", "1", "2"]], [null]]) {
    try { new URLSearchParams(bad as any); out.push("no throw"); } catch (e) { const x = e as Error & { code: string }; out.push(x.name, x.message, x.code); }
  }
  return out;
}

// p59_sort_compare (m2: the argument is ignored, as Node does)
export function p59(): unknown[] {
  const p: any = new URLSearchParams("b=1&a=2");
  p.sort((x: unknown, y: unknown) => 0);
  return [p.toString()];
}

// p60_idna_all (M2: right-to-left labels, joiners, Ada's normalization, astral code points)
export function p60(): unknown[] {
  const out: unknown[] = [];
  const hosts = ["\u05e2\u05d1\u05e8\u05d9\u05ea.com", "\u05d0.1a", "a\u05d0", "\u0627\u0661", "\u0627\u0031", "\u0661\u0627", "1\u05d0",
    "\u0915\u094d\u200c", "\u0915\u094d\u200d", "\u0628\u200c\u0628", "a\u200cb", "a\u200d", "\u0628\u200d\u0628",
    "a\u1e69\u0327.com", "a\u0897\u0316", "a\u0316\u0897", "\u{105d2}\u0307", "e\u0301\u0327", "\uac00\u11a8", "\uac01\u11a8", "\u1100\u1161\u11a8",
    "\u{1f600}.com", "\u{20000}.cn", "\u{1d400}b", "\u0301a", "\u05d0\u0301", "\u00e9.xn--55a", "\u00e9.xn--ls8h", "\u00e9.xn--0ca", "\u00e9.XN--BCHER-KVA"];
  for (const h of hosts) {
    try { out.push(new URL("http://" + h + "/").hostname); } catch (e) { out.push((e as Error).message); }
  }
  out.push(URL.canParse("http://" + "\u00e9".repeat(8192) + "/"), URL.canParse("http://" + "\u00e9".repeat(8193) + "/"));
  return out;
}

// p61_idna_always_fail (m4: code points Node fails in every context are failures, not refusals)
export function p61(): unknown[] {
  return ["\ufdd0", "\uffff", "\ue000", "\u{10fffd}", "\u{e0001}", "\u{2fffe}", "\u1fff"].map((c) => URL.canParse("http://a" + c + "b/"));
}
