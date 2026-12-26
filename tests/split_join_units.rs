//! J105-PT95: the runtime's `split` and `join`. 50,000 seeded pairs (ASCII, Latin-1, Thai, astral, lone
//! surrogates at the edges of parts and beside the separator, empty parts, empty text) answer as Node
//! does (`fixtures/split_join_units.mjs`), and no part or joined text holds a pair as two code points.
//! A host's string that does hold one (no JS string does) is still answered as its UTF-16 units are:
//! `str.split` / `str.join` alone would keep the two halves apart. The surrogate test itself
//! (`_js_lacks_surrogate`) refuses exactly U+D800..U+DFFF, over every code point.

use std::process::Command;

const NODE: &str = include_str!("fixtures/split_join_units.node.txt");

const SCRIPT: &str = r##"
import hashlib, random, re, sys
sys.path.insert(0, sys.argv[1])
import _crabpot_runtime as r

PIECES = ["a", "b", " ", ",", "\n", "\r", "\u00e9", "\u00ff", "\u0e01", "\u0e44", "\U0001f600", "\U0001d54f",
          "\ud800", "\ud83d", "\ude00", "\udfff"]
SEPARATORS = [",", "\n", "\r\n", ", ", "a", " ", "", "\u00e9", "\u0e01", "\U0001f600", "\ud83d", "\ude00"]
PAIR = re.compile("[\ud800-\udbff][\udc00-\udfff]")
state = 95
def below(n):
    global state
    state = state * 48271 % 2147483647
    return state % n
def canonical(text):
    return text.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "surrogatepass")
def word():
    return canonical("".join(PIECES[below(len(PIECES))] for _ in range(below(4))))
def units(text):
    assert PAIR.search(text) is None, ascii(text)
    data = text.encode("utf-16-be", "surrogatepass")
    return ".".join("%x" % int.from_bytes(data[i:i + 2], "big") for i in range(0, len(data), 2))
def listed(items):
    return "|".join(map(units, items)) + "#" + str(len(items))

digest = hashlib.sha256()
for i in range(50000):
    separator = SEPARATORS[below(7 if below(3) else len(SEPARATORS))]
    glue = SEPARATORS[below(7 if below(3) else len(SEPARATORS))]
    words = [word() for _ in range(below(5))]
    # JS `words.join(separator)`: halves that meet form one character.
    text = canonical(separator.join(words))
    parts = r._js_m_split(text, separator)
    joined = r._js_m_join(parts, glue)
    assert r._js_list_join(parts, glue) == joined
    both = r._js_list_join(words, glue)
    assert r._js_m_join(words, glue) == both
    assert r._js_split_len(text, separator) == len(parts)
    digest.update((";".join([listed(parts), units(joined), units(both)]) + "\n").encode())
    if i % 1000 == 999:
        print(digest.hexdigest())
        digest = hashlib.sha256()

# A host's strings: a pair may sit there as two code points, in the text or across a join.
rnd = random.Random(95)
pool = PIECES + ["\ud83d\ude00"]
bad = 0
for _ in range(20000):
    separator = SEPARATORS[rnd.randrange(6)]
    words = ["".join(rnd.choice(pool) for _ in range(rnd.randrange(4))) for _ in range(rnd.randrange(4))]
    text = separator.join(words)
    cut = [canonical(part) for part in r._js_code_units(text).split(separator)]
    bad += r._js_m_split(text, separator) != cut
    bad += r._js_list_join(words, separator) != canonical(separator.join(words))
    bad += r._js_m_join(words, separator) != canonical(separator.join(words))
print("host", bad)

wrong = sum(r._js_lacks_surrogate("\u0e01" + chr(c)) == (0xD800 <= c <= 0xDFFF) for c in range(0x110000))
print("surrogate test", wrong, r._js_lacks_surrogate(""), r._js_lacks_surrogate("\ud83d\ude00"))
"##;

#[test]
fn split_and_join_answer_as_node_and_keep_host_strings() {
    let dir = std::env::temp_dir().join(format!("crabpot-split-join-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in crabpot::runtime_files("_crabpot_runtime", None, &crabpot::Host::default())
    {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let python = std::env::var("CRABPOT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let out = Command::new(python)
        .args(["-c", SCRIPT])
        .arg(&dir)
        .current_dir(&dir)
        .output()
        .expect("python");
    std::fs::remove_dir_all(&dir).ok();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let want = format!("{NODE}host 0\nsurrogate test 0 True False\n");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), want);
}
