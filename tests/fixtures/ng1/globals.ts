// J105-NG1: process, navigator, console as a value, global, self, escape, unescape, crypto.randomUUID, WeakSet
// entries, run with a fixed environment (tests/ng1_globals.rs); what differs by OS (platform names, the processor
// count, variables the OS adds) is not printed. Generic fixture; `.node.*.txt` recorded from Node 26.13.0.

export function probe(): void {
  {
    // p01_typeofs
    console.log(typeof process, typeof process.env, typeof process.emitWarning, typeof navigator, typeof console, typeof console.log);
  }
  {
    // p02_env_missing
    console.log(process.env.NG1_MISSING, process.env.NG1_PRESET_A, 'NG1_MISSING' in process.env, 'NG1_PRESET_A' in process.env);
  }
  {
    // p03_env_write
    process.env.NG1_W = 1 as any; console.log(process.env.NG1_W, typeof process.env.NG1_W); process.env.NG1_B = true as any; console.log(process.env.NG1_B); process.env.NG1_E = ''; console.log(JSON.stringify(process.env.NG1_E), 'NG1_E' in process.env); delete process.env.NG1_E; console.log('NG1_E' in process.env, process.env.NG1_E);
  }
  {
    // p04_env_keys
    process.env.NG1_Z = 'z'; process.env.NG1_PRESET_B = 'b2'; console.log(Object.keys(process.env).filter((k) => k.startsWith('NG1_')).join(','));
  }
  {
    // p05_platform
    console.log(typeof process.platform, ['darwin', 'linux'].includes(process.platform), typeof navigator.platform, navigator.userAgent, process.version);
  }
  {
    // p06_tty
    console.log(process.stdout.isTTY, process.stderr.isTTY, process.stdout.fd, process.stderr.fd, !!process.stdout);
  }
  {
    // p08_pid
    console.log(typeof process.pid, process.pid > 0, Number.isInteger(process.pid));
  }
  {
    // p09_self_global
    console.log(typeof self, typeof global, global === globalThis); try { console.log(self); } catch (e) { console.log((e as Error).name, (e as Error).message); }
  }
  {
    // p10_escape
    console.log(escape('ä€😀'), escape('A-Z@*_+-./ ~%'), escape(''), escape(12));
  }
  {
    // p11_unescape
    console.log(unescape('%u20AC%zz%41%'), unescape('%uD83D%uDE00'), unescape(escape('x😀y')), unescape('%4'), unescape('%u12'));
  }
  {
    // p12_random_uuid
    const a = crypto.randomUUID(); const b = crypto.randomUUID(); console.log(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(a), a !== b, a.length, typeof crypto.randomUUID, !!crypto.randomUUID);
  }
  {
    // p13_weakset_entries
    const o = {}; const w = new WeakSet([o, [1]]); console.log(w.has(o), new WeakSet(null).has(o), new WeakSet(undefined).has(o)); try { new WeakSet([1 as any]); } catch (e) { console.log((e as Error).name, (e as Error).message); } try { new WeakSet(5 as any); } catch (e) { console.log((e as Error).name, (e as Error).message); }
  }
  {
    // p14_weakset_symbols
    const s = Symbol('x'); console.log(new WeakSet([s]).has(s)); try { new WeakSet([Symbol.for('r')]); } catch (e) { console.log((e as Error).message); } console.log(new WeakSet([Object.prototype]).has(Object.prototype));
  }
  {
    // p15_console_value
    if (console && console.warn) console.warn('warned'); const w = console.error; w('via value');
  }
  {
    // p16_env_destructure
    const { NG1_PRESET_A, NG1_NOPE } = process.env; console.log(NG1_PRESET_A, NG1_NOPE);
  }
  {
    // p17_strings
    console.log(String(process), String(process.env), `${navigator}`, String(console));
  }
  {
    // p19_env_number_key
    process.env[1 as any] = 'one'; console.log(process.env[1 as any], process.env['1']);
  }
  {
    // p21_env_optional
    console.log(process.env?.NG1_PRESET_B, process.env?.NG1_NOPE);
  }
  {
    // p22_navigator_misc
    console.log(navigator.foo, navigator.userAgent.length);
  }
  {
    // p24_env_json
    console.log(JSON.stringify(process.env).includes('"NG1_PRESET_A":"1"'), JSON.stringify(process.env).includes('"NG1_W":"1"'));
  }
}
