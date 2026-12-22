// J105-NG2X: Node's answers to the WPT subset of `wpt.json`, written once to `wpt.node.json` and never edited:
// `node record.mjs wpt.json wpt.node.json`. A `url` case answers its getters or "FAIL"; a `setters` case answers
// the getters after the setter, "FAIL" when its href does not parse, or "THROW <code>" when the setter throws.
import { readFileSync, writeFileSync } from 'node:fs';
const doc = JSON.parse(readFileSync(process.argv[2], 'utf8'));
const read = (u) => [u.href, u.origin, u.protocol, u.username, u.password, u.host, u.hostname, u.port, u.pathname, u.search, u.hash];
const url = doc.url.map(([input, base]) => { try { return read(base === null ? new URL(input) : new URL(input, base)); } catch { return 'FAIL'; } });
const setters = doc.setters.map(([href, key, value]) => {
  let u;
  try { u = new URL(href); } catch { return 'FAIL'; }
  try { u[key] = value; } catch (e) { return 'THROW ' + e.code; }
  return read(u);
});
writeFileSync(process.argv[3], JSON.stringify({ node: process.version, url, setters }) + '\n');
